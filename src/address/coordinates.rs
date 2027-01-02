use geo::{Intersects, Point};
use rusqlite::Connection;
use std::collections::HashSet;

use super::entity::{leaf, match_sources, query_match};
use super::filter;
use super::street::divided_streets;
use super::{house_number, query_opts};
use crate::admin_level::geometry::bounding_box;
use crate::admin_level::repository as admin_level_repository;
use crate::admin_level::admin_levels_by_location;
use crate::admin_level::spatial_index::nearest_street;
use crate::house_number::house_numbers;

const NEAREST_ROWS: usize = 50;

const WORLD_BOUNDING_BOX: bounding_box = bounding_box {
  min_lat: -90.0,
  max_lat: 90.0,
  min_lon: -180.0,
  max_lon: 180.0,
};

fn paths_at<'a>(
  conn: &Connection,
  sources: &'a match_sources,
  id: i64,
  point: &Point<f64>,
) -> Vec<&'a Vec<i64>> {
  let paths = sources.paths_of(id);
  if paths.len() < 2 {
    return paths.iter().collect();
  }
  let boxed: Vec<&Vec<i64>> = paths
    .iter()
    .filter(|path| path.first().is_some_and(|&leaf| sources.box_covers(leaf, point)))
    .collect();
  let leaves: Vec<i64> = boxed.iter().filter_map(|path| path.first().copied()).collect();
  let areas = admin_level_repository::geometry_by_ids(conn, &leaves);
  let inside: Vec<&Vec<i64>> = boxed
    .into_iter()
    .filter(|path| {
      areas
        .iter()
        .any(|(leaf, area)| path.first() == Some(leaf) && area.geometry().intersects(point))
    })
    .collect();
  if inside.is_empty() {
    paths.iter().collect()
  } else {
    inside
  }
}

// the nearest row of a street answers for the whole street
fn one_per_street(conn: &Connection, nearest: Vec<nearest_street>) -> Vec<nearest_street> {
  let ids: Vec<i64> = nearest.iter().map(|street| street.id).collect();
  let street_ids = admin_level_repository::street_ids_by_row(conn, &ids);
  let mut answered: HashSet<i64> = HashSet::new();
  nearest
    .into_iter()
    .filter(|street| street_ids.get(&street.id).is_none_or(|&street_id| answered.insert(street_id)))
    .take(filter::MAX_RESULTS as usize)
    .collect()
}

pub(super) fn run(
  conn: &Connection,
  house_numbers: &house_numbers,
  admin_levels_by_location: &admin_levels_by_location,
  iso: &str,
  latitude: f64,
  longitude: f64,
  opts: &query_opts,
) -> Vec<query_match> {
  let input_pt = Point::new(longitude, latitude);

  let envelope = opts.bounding.as_ref().map(|b| b.envelope).unwrap_or(WORLD_BOUNDING_BOX);
  let mut candidates = admin_levels_by_location.nearest(conn, input_pt, envelope);
  // the filters run on the candidates, before the heavy loads: the coordinate service never
  // moves a match's point and the leaf of a street is the street, so filtering here equals
  // filtering at the end, and the cut at ten is the cheap path
  if let Some(b) = opts.bounding.as_ref() {
    candidates.retain(|c| b.contains(c.closest_point.y(), c.closest_point.x()));
  }
  if let Some(threshold) = opts.min_quality {
    candidates.retain(|c| filter::coordinate_quality(c.distance_in_meters) >= threshold);
  }
  if let Some(levels) = opts.last_admin_levels.as_deref() {
    candidates.retain(|c| levels.contains(&c.level));
  }
  candidates.truncate(NEAREST_ROWS);
  let candidates = one_per_street(conn, candidates);
  crate::debug!("debug: candidates={}", candidates.len());
  let candidate_ids: Vec<i64> = candidates.iter().map(|c| c.id).collect();
  let mut sources = match_sources::load(conn, iso, &candidate_ids);
  sources.load_leaf_boxes(conn);
  let streets = divided_streets::of(conn, &candidate_ids);
  let numbers =
    house_number::at_point(house_numbers, input_pt, &candidates, &streets, &sources);

  let mut matches: Vec<query_match> = Vec::new();
  for c in &candidates {
    let own_meta = sources.meta.get(&c.id);
    let own_name = own_meta.map(|m| m.name.as_str()).unwrap_or_default();
    let reported = numbers.get(&c.id).map(house_number::reported);
    // a street inside two neighbourhoods is two answers, in the order the paths are enumerated
    for path in paths_at(conn, &sources, c.id, &c.closest_point) {
      // the path comes most-specific first; reversed before the stable sort so that, within one
      // level, the order is general → specific
      let ancestors = sources.ancestors_of(path.iter().rev());
      let leaf = leaf {
        id: c.id,
        level: c.level,
        name: own_name,
        relation_id: own_meta.and_then(|m| m.relation_id),
        way_id: own_meta.and_then(|m| m.way_id),
      };
      matches.push(query_match {
        coordinates_distance_in_meters: c.distance_in_meters,
        ..sources.match_at(
          &leaf,
          &ancestors,
          path,
          c.closest_point,
          reported.as_ref(),
          opts.friendly_name_format,
        )
      });
    }
  }

  filter::apply_filters_and_truncate(&mut matches, opts);
  matches
}
