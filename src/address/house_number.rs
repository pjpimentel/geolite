use geo::{Geometry, Point};
use std::cmp::Ordering;
use std::collections::HashMap;

use super::entity::{match_sources, query_house_number};
use super::street::divided_streets;
use crate::admin_level::level;
use crate::admin_level::repository::admin_area_row;
use crate::admin_level::spatial_index::nearest_street;
use crate::house_number::repository::stored_number;
use crate::house_number::resolution::{divided_street, numbered_row};
use crate::house_number::value::house_number;
use crate::house_number::{
  house_number_origin, house_number_resolution, house_numbers, policy,
  resolution, token,
};

const STORED_NUMBER_BONUS: f64 = 0.02;
const REFERENCED_NUMBER_BONUS: f64 = 0.01;

pub(super) struct placed_number {
  pub similarity_bonus: f64,
  pub resolution: house_number_resolution,
  pub is_on_the_row: bool,
  pub gap_to_the_nearest_known: u32,
}

impl placed_number {
  pub(super) fn by_closeness(&self, other: &placed_number) -> Ordering {
    (other.is_on_the_row.cmp(&self.is_on_the_row))
      .then(self.gap_to_the_nearest_known.cmp(&other.gap_to_the_nearest_known))
      .then(
        (self.resolution.off_the_ruler_in_meters)
          .total_cmp(&other.resolution.off_the_ruler_in_meters),
      )
  }
}

fn gap_to_the_nearest_known(wanted: &house_number, known: &[stored_number]) -> u32 {
  let Some(wanted) = wanted.leading_value() else {
    return u32::MAX;
  };
  known
    .iter()
    .filter_map(|stored| Some(stored.number.leading_value()?.abs_diff(wanted)))
    .min()
    .unwrap_or(u32::MAX)
}

struct street_numbers<'s> {
  by_row: HashMap<i64, Vec<stored_number>>,
  divided: HashMap<i64, divided_street<'s>>,
}

impl<'s> street_numbers<'s> {
  fn load(house_numbers: &house_numbers, ids: &[i64], streets: &'s divided_streets) -> Self {
    let mut wanted: Vec<i64> = ids.iter().copied().chain(streets.row_ids()).collect();
    wanted.sort_unstable();
    wanted.dedup();
    let by_row = house_numbers.numbers_by_admin_level(&wanted);
    let divided = streets
      .geometries()
      .map(|(street_id, geometry)| {
        let known = streets.rows[&street_id]
          .iter()
          .filter_map(|row| by_row.get(&row.id))
          .flatten()
          .cloned()
          .collect();
        (street_id, divided_street::of(geometry, known))
      })
      .collect();
    street_numbers {
      by_row,
      divided,
    }
  }

  fn row<'a>(
    &'a self,
    id: i64,
    sources: &match_sources,
    geometry: &'a Geometry<f64>,
  ) -> numbered_row<'a> {
    numbered_row {
      known: self.by_row.get(&id).map_or(&[], Vec::as_slice),
      geometry,
      street: sources.street_id_of(id).and_then(|street_id| self.divided.get(&street_id)),
    }
  }
}

fn similarity_bonus(wanted: &house_number, resolution: &house_number_resolution) -> f64 {
  if resolution.number != *wanted {
    return 0.0;
  }
  match resolution.origin {
    house_number_origin::osm_node(_) => STORED_NUMBER_BONUS,
    house_number_origin::references(_) | house_number_origin::reference { .. } => {
      REFERENCED_NUMBER_BONUS
    }
    house_number_origin::constants { .. } => 0.0,
  }
}

// before a street is known there is no country, so the query is read under every shape any
// country recognizes; each street then reads the number under the policy of its own country
pub(super) fn from_query(
  house_numbers: &house_numbers,
  query: &str,
  records: &[&admin_area_row],
  streets: &divided_streets,
  sources: &match_sources,
) -> HashMap<i64, placed_number> {
  if records.is_empty() || !token::has_house_number(query, &policy::EVERY_SHAPE) {
    return HashMap::new();
  }
  let ids: Vec<i64> = records.iter().map(|street| street.id).collect();
  let numbers = street_numbers::load(house_numbers, &ids, streets);
  let policy = sources.house_number_policy();

  records
    .iter()
    .filter_map(|street| {
      let wanted = token::first_house_number(query, &street.name, &policy)?;
      let row = numbers.row(street.id, sources, street.wkb.as_ref()?.geometry());
      let resolution = resolution::place(&wanted, &row, &policy)?;
      Some((
        street.id,
        placed_number {
          is_on_the_row: resolution.number == wanted,
          similarity_bonus: similarity_bonus(&wanted, &resolution),
          gap_to_the_nearest_known: gap_to_the_nearest_known(&wanted, row.known),
          resolution,
        },
      ))
    })
    .collect()
}

pub(super) fn at_point(
  house_numbers: &house_numbers,
  input_pt: Point<f64>,
  candidates: &[nearest_street],
  streets: &divided_streets,
  sources: &match_sources,
) -> HashMap<i64, house_number_resolution> {
  let ids: Vec<i64> = candidates.iter().map(|c| c.id).collect();
  let numbers = street_numbers::load(house_numbers, &ids, streets);
  let policy = sources.house_number_policy();

  candidates
    .iter()
    .filter_map(|c| {
      let row = numbers.row(c.id, sources, &c.geometry);
      resolution::number_at(input_pt, c.closest_point, &row, &policy).map(|read| (c.id, read))
    })
    .collect()
}

pub(super) fn on_street(
  house_numbers: &house_numbers,
  number: &str,
  street: &admin_area_row,
  streets: &divided_streets,
  sources: &match_sources,
) -> Option<house_number_resolution> {
  if street.admin_level != level::street {
    return None;
  }
  let policy = sources.house_number_policy();
  let wanted = house_number::recognize(number, &policy)?;
  let numbers = street_numbers::load(house_numbers, &[street.id], streets);
  let row = numbers.row(street.id, sources, street.wkb.as_ref()?.geometry());
  resolution::place(&wanted, &row, &policy)
}

pub(super) fn reported(resolution: &house_number_resolution) -> query_house_number {
  let (osm_node_ids, meters_per_number) = match &resolution.origin {
    house_number_origin::osm_node(node_id) => (vec![*node_id], None),
    house_number_origin::references(node_ids) => (node_ids.clone(), None),
    house_number_origin::reference {
      node_id,
      meters_per_number,
    } => (vec![*node_id], Some(*meters_per_number)),
    house_number_origin::constants { meters_per_number } => (vec![], Some(*meters_per_number)),
  };
  query_house_number {
    number: resolution.number.stored_form().to_string(),
    kind: resolution.origin.scenario(),
    osm_node_ids,
    meters_per_number,
  }
}
