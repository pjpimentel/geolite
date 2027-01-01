use geo::{Coord, Geometry, LineString};
use rusqlite::Connection;

use super::entity::admin_level;
use super::extract::{CHUNK_SIZE, extract_opts, identity_of, known_way_ids, write_batch, written};
use super::id::admin_level_id;
use super::rules::rules_of;
use super::scale::level;
use crate::database::store::base_pool;
use crate::osm_way::traffic;
use crate::progress_report;

struct way_work {
  way_id: u64,
  names: Vec<Option<String>>,
  post_code: Option<String>,
  road_ref: Option<String>,
  traffic: traffic,
  coords: Vec<Coord<f64>>,
}

pub(super) fn run(
  conn: &Connection,
  opts: &extract_opts,
  pool: &mut base_pool,
  mut progress: impl FnMut(progress_report),
) -> written {
  let (include, exclude) = rules_of(level::street);
  let rules = [include, exclude].concat();
  let known = known_way_ids(pool, level::street);
  let candidate_ids: Vec<u64> = crate::osm_way::repository::candidate_ids_by_tags(conn, &rules)
    .into_iter()
    .filter(|id| !known.contains(id))
    .collect();

  let total = candidate_ids.len() as u64;
  progress(progress_report {
    total: Some(total),
    processed: 0,
  });
  let mut written = written {
    kept: 0,
    dropped: 0,
  };
  if candidate_ids.is_empty() {
    return written;
  }

  // the per-item geometry work (line assembly) is far cheaper than the
  // single-connection db read/write that bounds this stage, so processing
  // sequentially is as fast as a worker pool without the channel overhead
  let mut processed: u64 = 0;
  for chunk in candidate_ids.chunks(CHUNK_SIZE) {
    let works = load_chunk(conn, chunk, opts.name_tags);
    processed += works.len() as u64;
    let mut batch: Vec<admin_level> = Vec::new();
    for w in works {
      if let Some(row) = process_one_way(w, opts) {
        batch.push(row);
      }
    }
    let wrote = write_batch(pool, batch);
    written.kept += wrote.kept;
    written.dropped += wrote.dropped;
    progress(progress_report {
      total: Some(total),
      processed,
    });
  }
  written
}

fn load_chunk(conn: &Connection, chunk: &[u64], name_tags: &[&str]) -> Vec<way_work> {
  let mut works: Vec<way_work> = Vec::new();
  for row in crate::osm_way::repository::way_coords_chunk(conn, chunk, name_tags) {
    let coord = Coord {
      x: row.lon,
      y: row.lat,
    };
    match works.last_mut().filter(|work| work.way_id == row.way_id) {
      Some(work) => work.coords.push(coord),
      None => works.push(way_work {
        way_id: row.way_id,
        traffic: traffic::of(row.oneway.as_deref(), row.junction.as_deref()),
        names: row.names,
        post_code: row.post_code,
        road_ref: row.road_ref,
        coords: vec![coord],
      }),
    }
  }
  works
}

fn process_one_way(mut w: way_work, opts: &extract_opts) -> Option<admin_level> {
  if w.coords.is_empty() {
    return None;
  }
  if w.traffic == traffic::against_the_points {
    w.coords.reverse();
  }

  // streets are always lines — never polygon, even if the ring is closed
  let geom = Geometry::LineString(LineString(w.coords));

  let identity = identity_of(opts, level::street, &geom, &w.names)?;
  Some(admin_level {
    id: admin_level_id::from_way(w.way_id),
    level: level::street,
    name: identity.name,
    country_iso_code: Some(identity.iso.to_string()),
    post_code: w.post_code,
    road_ref: w.road_ref,
    two_way: w.traffic == traffic::both_ways,
    wkb: geom.into(),
  })
}
