use std::collections::HashMap;

use geo::{Centroid, Closest, ClosestPoint, Distance, Geometry, Haversine, Point};
use rusqlite::Connection;

use super::entity::{leaf, match_sources, query_match, round5};
use super::house_number::{self, placed_number};
use super::street::divided_streets;
use super::{filter, query_opts};
use crate::admin_level::{admin_levels_by_location, heading, level};
use crate::admin_level::repository::{self as admin_level_repository, admin_area_row};
use crate::admin_level_hierarchy::search_index::{self, search_hit, search_tier, tantivy_index};
use crate::house_number::{house_numbers, policy, token};

const MAX_FTS_HITS: u8 = 50;
const IDS_PER_READ: usize = 30_000;

// a region restricts the ranking inside tantivy rather than filtering after the fts cut, so a
// match of the region ranked below the global cap is not lost; the exact containment of the
// polygon runs in the filters
pub(super) fn region_of(
  conn: &Connection,
  admin_levels_by_location: &admin_levels_by_location,
  opts: &query_opts,
) -> Option<Vec<i64>> {
  opts
    .bounding
    .as_ref()
    .map(|b| {
      let mut ids = admin_levels_by_location.ids_in_bounding_box(conn, b.envelope);
      for chunk in ids.clone().chunks(IDS_PER_READ) {
        ids.extend(admin_level_repository::street_ids_by_row(conn, chunk).into_values());
      }
      ids.sort_unstable();
      ids.dedup();
      ids
    })
}

// the fts runs on the full text: a number can be part of the street name ("25" in
// "rua 25 de marco"), so stripping it would break the match; the house number is resolved per
// candidate afterwards, under the policy of the candidate's country, which is not known here:
// the words are read under every shape, and they only mark optional tokens
pub(super) fn hits_at(
  index: &tantivy_index,
  tier: search_tier,
  text: &str,
  opts: &query_opts,
  region: Option<&[i64]>,
) -> Vec<search_hit> {
  if region.is_some_and(|ids| ids.is_empty()) {
    return vec![];
  }
  index.search(
    tier,
    text,
    &token::house_number_words(text, &policy::EVERY_SHAPE),
    MAX_FTS_HITS as usize,
    opts.last_admin_levels.as_deref(),
    region,
  )
}

pub(super) fn matches_of(
  conn: &Connection,
  house_numbers: &house_numbers,
  iso: &str,
  text: &str,
  query_tokens: &[String],
  hits: &[search_hit],
  opts: &query_opts,
) -> Vec<query_match> {
  let hit_ids: Vec<i64> = hits.iter().map(|hit| hit.admin_level_id).collect();
  let streets = divided_streets::of(conn, &hit_ids);
  let mut ids: Vec<i64> = hit_ids.iter().copied().chain(streets.row_ids()).collect();
  ids.sort_unstable();
  ids.dedup();
  let mut sources = match_sources::load(conn, iso, &ids);
  sources.load_leaf_boxes(conn);
  let records = crate::admin_level::repository::load_full_by_ids(conn, sources.country, &ids);
  let record_map: HashMap<i64, &admin_area_row> = records.iter().map(|r| (r.id, r)).collect();
  let street_records: Vec<&admin_area_row> = records
    .iter()
    .filter(|r| r.admin_level == level::street)
    .collect();
  let numbers = 
    house_number::from_query(house_numbers, text, &street_records, &streets, &sources);

  // a hit is one path of an area, and its ordinal names the path; a street kept in a row per
  // direction is one hit, and answers one match per direction
  let mut matches: Vec<query_match> = hits
    .iter()
    .flat_map(|hit| {
      let Some(path) = sources.path_at(hit.admin_level_id, hit.ordinal) else {
        crate::debug!(
          "debug: hit {} ordinal {} has no path: the index is out of step with the hierarchy",
          hit.admin_level_id,
          hit.ordinal
        );
        return Vec::new();
      };
      let rows: Vec<&admin_area_row> = streets
        .rows_beside(hit.admin_level_id, &sources)
        .iter()
        .filter_map(|id| record_map.get(id).copied())
        .collect();
      one_per_direction(rows, &sources, &streets, path, &numbers)
        .into_iter()
        .filter_map(|answered| {
          build_match(&answered, &sources, query_tokens, hit, path, &numbers, opts)
        })
        .collect()
    })
    .collect();

  matches.sort_by(|a, b| {
    b.score
      .partial_cmp(&a.score)
      .unwrap_or(std::cmp::Ordering::Equal)
      .then_with(|| {
        b.similarity
          .partial_cmp(&a.similarity)
          .unwrap_or(std::cmp::Ordering::Equal)
      })
  });

  filter::apply_filters_and_truncate(&mut matches, opts);
  matches
}

fn resting_point(
  record: &admin_area_row,
  geometry: &Geometry<f64>,
  sources: &match_sources,
  path: &[i64],
) -> Option<Point<f64>> {
  let centroid = geometry.centroid()?;
  if record.admin_level != level::street {
    return Some(centroid);
  }
  let toward = match (sources.paths_of(record.id).len() > 1, path.first()) {
    (true, Some(&leaf)) => sources.center_of(leaf).unwrap_or(centroid),
    _ => centroid,
  };
  match geometry.closest_point(&toward) {
    Closest::SinglePoint(point) | Closest::Intersection(point) => Some(point),
    Closest::Indeterminate => Some(centroid),
  }
}

struct answered_row<'a> {
  record: &'a admin_area_row,
  resting: Point<f64>,
}

fn one_per_direction<'a>(
  rows: Vec<&'a admin_area_row>,
  sources: &match_sources,
  streets: &divided_streets,
  path: &[i64],
  numbers: &HashMap<i64, placed_number>,
) -> Vec<answered_row<'a>> {
  let mut answered: Vec<(answered_row, f64)> = rows
    .into_iter()
    .filter_map(|record| {
      let (resting, off_the_street) = resting_point_of(record, sources, streets, path)?;
      Some((
        answered_row {
          record,
          resting,
        },
        off_the_street,
      ))
    })
    .collect();
  answered.sort_by(|(a, off_a), (b, off_b)| {
    match (numbers.get(&a.record.id), numbers.get(&b.record.id)) {
      (Some(a), Some(b)) => a.by_closeness(b),
      (a, b) => b.is_some().cmp(&a.is_some()).then(off_a.total_cmp(off_b)),
    }
  });
  let mut directions: Vec<Option<heading>> = Vec::new();
  answered.retain(|(row, _)| {
    let direction = sources.side_of(row.record.id).and_then(|side| side.heading);
    let is_new = !directions.contains(&direction);
    directions.push(direction);
    is_new
  });
  answered.into_iter().map(|(row, _)| row).collect()
}

// a street with no number asked rests at one place whatever its directions: each row answers the
// point of its own nearest to it
pub(super) fn resting_point_of(
  record: &admin_area_row,
  sources: &match_sources,
  streets: &divided_streets,
  path: &[i64],
) -> Option<(Point<f64>, f64)> {
  let geometry = record.wkb.as_ref()?.geometry();
  let Some(whole) = streets.geometry_of(record.id, sources) else {
    return Some((resting_point(record, geometry, sources, path)?, 0.0));
  };
  let of_the_street = resting_point(record, whole, sources, path)?;
  let own = match geometry.closest_point(&of_the_street) {
    Closest::SinglePoint(point) | Closest::Intersection(point) => point,
    Closest::Indeterminate => geometry.centroid()?,
  };
  Some((own, Haversine.distance(own, of_the_street)))
}

fn build_match(
  answered: &answered_row,
  sources: &match_sources,
  query_tokens: &[String],
  hit: &search_hit,
  path: &[i64],
  numbers: &HashMap<i64, placed_number>,
  opts: &query_opts,
) -> Option<query_match> {
  let record = answered.record;
  let number = numbers.get(&record.id);
  let point = number.map_or(answered.resting, |placed| placed.resolution.point);

  let ancestors = sources.ancestors_of(path.iter());
  let leaf = leaf {
    id: record.id,
    level: record.admin_level,
    name: &record.name,
    relation_id: record.relation_id,
    way_id: record.way_id,
  };
  let own_meta = sources.meta.get(&record.id);
  let coverage = search_index::coverage(
    query_tokens,
    (&record.name, own_meta.and_then(|m| m.post_code.as_deref())),
    ancestors.iter().map(|a| (a.name.as_str(), a.post_code.as_deref())),
  );

  let bonus = number.map_or(0.0, |placed| placed.similarity_bonus);
  let similarity = round5(coverage as f64 + bonus) as f32;
  let reported = number.map(|placed| house_number::reported(&placed.resolution));

  Some(query_match {
    similarity: Some(similarity),
    score: Some(hit.score * (1.0 + bonus as f32)),
    ..sources.match_at(
      &leaf,
      &ancestors,
      path,
      point,
      reported.as_ref(),
      opts.friendly_name_format,
    )
  })
}
