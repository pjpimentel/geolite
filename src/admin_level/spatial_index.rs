use geo::{Distance, Geometry, Haversine, LineString, Point};
use rusqlite::Connection;
use std::num::NonZeroUsize;
use std::sync::mpsc;
use std::thread;

use super::geometry::{admin_geometry, bounding_box, closest_on_line, envelope_of};
use super::location_file::{self, contents, large_admin_level, reader};
use super::location_grid::{coverage, is_large, window};
use super::repository;
use super::scale::level;
use crate::database::store;
use crate::progress_report;

const BATCH_SIZE: usize = 50_000;
const MAX_WORKERS: usize = 8;

type boxes = Vec<(u64, bounding_box)>;

pub fn clear(conn: &Connection) {
  store::remove_admin_levels_by_location(sqlite_path_of(conn));
}

pub fn run(conn: &Connection, progress: impl Fn(progress_report)) {
  clear(conn);

  let total = repository::count_with_geometry(conn) as u64;
  progress(progress_report {
    total: Some(total),
    processed: 0,
  });

  if total == 0 {
    return;
  }

  let mut contents = contents::default();
  let mut processed = 0u64;
  scan(conn, |batch| {
    processed += batch.len() as u64;
    for (id, bbox) in batch {
      if is_large(&bbox) {
        contents.large.push(large_admin_level { id, bbox });
      } else {
        contents.located.extend(window::of(&bbox).cells().map(|cell| (cell, id)));
      }
    }
    progress(progress_report {
      total: Some(total),
      processed,
    });
  });
  location_file::write(
    &store::admin_levels_by_location_path_of(sqlite_path_of(conn)),
    contents,
  );
}

fn sqlite_path_of(base: &Connection) -> &str {
  base.path().expect("a base is a file")
}

fn scan(conn: &Connection, mut take: impl FnMut(boxes)) {
  let path = sqlite_path_of(conn);
  let (min_id, max_id) = repository::id_range_with_geometry(conn);
  let n_workers = thread::available_parallelism()
    .map(NonZeroUsize::get)
    .unwrap_or(4)
    .min(MAX_WORKERS);
  let range_size = (max_id - min_id) / n_workers as i64 + 1;

  let (tx, rx) = mpsc::channel::<boxes>();

  thread::scope(|s| {
    for i in 0..n_workers {
      let tx = tx.clone();
      let range_start = min_id + i as i64 * range_size;
      let range_end = if i + 1 == n_workers {
        max_id
      } else {
        range_start + range_size - 1
      };
      s.spawn(move || scan_range(path, range_start, range_end, &tx));
    }

    drop(tx);
    rx.into_iter().for_each(&mut take);
  });
}

fn scan_range(path: &str, range_start: i64, range_end: i64, tx: &mpsc::Sender<boxes>) {
  let reader = store::open_base_readonly(path);
  let mut last_id = range_start - 1;
  loop {
    let page = repository::load_wkb_page(&reader, last_id, range_end, BATCH_SIZE);
    if page.is_empty() {
      break;
    }
    last_id = page.last().unwrap().0;
    let batch = page
      .iter()
      .filter_map(|(id, wkb)| Some((*id as u64, envelope_of(wkb.geometry())?)))
      .collect();
    tx.send(batch).ok();
  }
}

const NEAREST_DELTA_DEG: f64 = 0.1;

pub struct nearest_street {
  pub id: i64,
  pub level: level,
  pub closest_point: Point<f64>,
  pub distance_in_meters: Option<u32>,
  pub geometry: Geometry<f64>,
}

pub struct admin_levels_by_location(Option<reader>);

impl admin_levels_by_location {
  pub fn of_base(sqlite_path: &str) -> Self {
    admin_levels_by_location(
      store::bytes_of(sqlite_path, store::ADMIN_LEVELS_BY_LOCATION_FILE).and_then(reader::over),
    )
  }

  pub fn is_present(&self) -> bool {
    self.0.is_some()
  }

  // the streets nearest to a point: the cells narrow them to a window of 0.1° around the point
  // inside the envelope, each one's closest point is measured on the ground, and the answer comes
  // most specific level first, closest first within a level
  pub fn nearest(
    &self,
    conn: &Connection,
    point: Point<f64>,
    envelope: bounding_box,
  ) -> Vec<nearest_street> {
    let around = bounding_box {
      min_lon: point.x() - NEAREST_DELTA_DEG,
      max_lon: point.x() + NEAREST_DELTA_DEG,
      min_lat: point.y() - NEAREST_DELTA_DEG,
      max_lat: point.y() + NEAREST_DELTA_DEG,
    };
    let found = self.found_in(&around.intersection(&envelope).unwrap_or(around));
    let mut ids = found.certain;
    ids.extend(found.to_check);
    ids.sort_unstable();
    ids.dedup();
    let mut streets: Vec<(i64, admin_geometry)> = Vec::new();
    repository::each_street_geometry(conn, &ids, |id, wkb| {
      let touches = |bbox: bounding_box| bbox.intersects(&around) && bbox.intersects(&envelope);
      if envelope_of(wkb.geometry()).is_some_and(touches) {
        streets.push((id, wkb));
      }
    });
    measured(point, streets)
  }

  // ascending. an id in a cell that lies whole inside the box is in it for sure; one seen only in
  // the cells of the edge has its own box checked
  pub fn ids_in_bounding_box(&self, conn: &Connection, bbox: bounding_box) -> Vec<i64> {
    let found = self.found_in(&bbox);
    let mut ids = found.certain;
    ids.sort_unstable();
    ids.dedup();
    let mut to_check = found.to_check;
    to_check.sort_unstable();
    to_check.dedup();
    to_check.retain(|id| ids.binary_search(id).is_err());
    repository::each_geometry(conn, &to_check, |id, wkb| {
      if envelope_of(wkb.geometry()).is_some_and(|own| own.intersects(&bbox)) {
        ids.push(id);
      }
    });
    ids.sort_unstable();
    ids
  }

  fn found_in(&self, bbox: &bounding_box) -> found {
    let mut found = found::default();
    let Some(reader) = &self.0 else {
      return found;
    };
    found.certain.extend(
      reader
        .large()
        .iter()
        .filter(|large| large.bbox.intersects(bbox))
        .map(|large| large.id as i64),
    );
    reader.each_cell(&window::of(bbox), |covered, ids| {
      let kept = match covered {
        coverage::inside => &mut found.certain,
        _ => &mut found.to_check,
      };
      kept.extend(ids.iter().map(|&id| id as i64));
    });
    found
  }
}

#[derive(Default)]
struct found {
  certain: Vec<i64>,
  to_check: Vec<i64>,
}

fn measured(point: Point<f64>, streets: Vec<(i64, admin_geometry)>) -> Vec<nearest_street> {
  crate::debug!("debug: streets={} for lon={} lat={}", streets.len(), point.x(), point.y());

  let mut rej_not_linestring = 0;
  let mut rej_empty = 0;
  let mut rej_indeterminate = 0;
  let mut min_dist = f64::MAX;

  let mut candidates: Vec<nearest_street> = Vec::new();
  for (id, wkb) in streets {
    let geom = wkb.into_geometry();
    let linestrings: Vec<&LineString<f64>> = match &geom {
      Geometry::LineString(ls) => vec![ls],
      Geometry::MultiLineString(mls) => mls.0.iter().collect(),
      _ => {
        rej_not_linestring += 1;
        continue;
      }
    };
    let mut best: Option<(Point<f64>, f64)> = None;
    let mut had_non_empty = false;
    for ls in linestrings {
      if ls.0.is_empty() {
        continue;
      }
      had_non_empty = true;
      if let Some(p) = closest_on_line(ls, &point) {
        let d = Haversine.distance(point, p);
        if best.is_none_or(|(_, bd)| d < bd) {
          best = Some((p, d));
        }
      }
    }
    if !had_non_empty {
      rej_empty += 1;
      continue;
    }
    let (closest_point, dist) = match best {
      Some(b) => b,
      None => {
        rej_indeterminate += 1;
        continue;
      }
    };
    if dist < min_dist {
      min_dist = dist;
    }
    candidates.push(nearest_street {
      id,
      level: level::street,
      closest_point,
      distance_in_meters: Some(dist.round().clamp(0.0, u32::MAX as f64) as u32),
      geometry: geom,
    });
  }

  crate::debug!(
    "debug: rejections not_linestring={} empty={} indeterminate={} min_dist_m={:.2}",
    rej_not_linestring,
    rej_empty,
    rej_indeterminate,
    min_dist
  );

  candidates.sort_by(|a, b| {
    b.level
      .cmp(&a.level)
      .then(a.distance_in_meters.cmp(&b.distance_in_meters))
      .then(a.id.cmp(&b.id))
  });
  candidates
}
