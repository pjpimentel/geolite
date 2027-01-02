use rusqlite::Connection;

use super::entity::{leaf, match_sources, query_match};
use super::house_number;
use super::street::divided_streets;
use super::text::resting_point_of;
use crate::house_number::house_numbers;

pub(super) fn run(
  conn: &Connection,
  iso: &str,
  id: i64,
  path: &[i64],
  number: Option<(&house_numbers, &str)>,
) -> Option<query_match> {
  let mut sources = match_sources::load(conn, iso, &[id]);
  if !sources.paths_of(id).iter().any(|known| known == path) {
    return None;
  }
  sources.load_leaf_boxes(conn);
  let record =
    crate::admin_level::repository::load_full_by_ids(conn, sources.country, &[id]).pop()?;
  let streets = divided_streets::of(conn, &[id]);
  let (resting, _) = resting_point_of(&record, &sources, &streets, path)?;
  let placed = match number {
    Some((house_numbers, number)) => {
      Some(house_number::on_street(house_numbers, number, &record, &streets, &sources)?)
    }
    None => None,
  };
  let point = placed.as_ref().map_or(resting, |placed| placed.point);
  let reported = placed.as_ref().map(house_number::reported);
  let ancestors = sources.ancestors_of(path.iter());
  let leaf = leaf {
    id: record.id,
    level: record.admin_level,
    name: &record.name,
    relation_id: record.relation_id,
    way_id: record.way_id,
  };
  Some(sources.match_at(&leaf, &ancestors, path, point, reported.as_ref(), None))
}
