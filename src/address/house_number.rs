use geo::Point;
use std::collections::HashMap;

use super::entity::query_house_number;
use crate::admin_level::level;
use crate::admin_level::repository::admin_area_row;
use crate::admin_level::spatial_index::nearest_street;
use crate::house_number::repository::stored_number;
use crate::house_number::value::house_number;
use crate::house_number::{
  house_number_origin, house_number_policy, house_number_resolution, house_numbers, policy,
  resolution, token,
};

const STORED_NUMBER_BONUS: f64 = 0.02;
const REFERENCED_NUMBER_BONUS: f64 = 0.01;

pub(super) struct placed_number {
  pub similarity_bonus: f64,
  pub resolution: house_number_resolution,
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
  streets: &[&admin_area_row],
  policy_of: impl Fn(i64) -> house_number_policy,
) -> HashMap<i64, placed_number> {
  if streets.is_empty() || !token::has_house_number(query, &policy::EVERY_SHAPE) {
    return HashMap::new();
  }
  let street_ids: Vec<i64> = streets.iter().map(|street| street.id).collect();
  let by_street = house_numbers.numbers_by_admin_level(&street_ids);
  let no_numbers: Vec<stored_number> = Vec::new();

  streets
    .iter()
    .filter_map(|street| {
      let policy = policy_of(street.id);
      let wanted = token::first_house_number(query, &street.name, &policy)?;
      let known = by_street.get(&street.id).unwrap_or(&no_numbers);
      let geometry = street.wkb.as_ref()?.geometry();
      let resolution = resolution::place(&wanted, known, geometry, &policy)?;
      let similarity_bonus = similarity_bonus(&wanted, &resolution);
      Some((
        street.id,
        placed_number {
          similarity_bonus,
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
  policy_of: impl Fn(i64) -> house_number_policy,
) -> HashMap<i64, house_number_resolution> {
  let street_ids: Vec<i64> = candidates.iter().map(|c| c.id).collect();
  let by_street = house_numbers.numbers_by_admin_level(&street_ids);
  let no_numbers: Vec<stored_number> = Vec::new();

  candidates
    .iter()
    .filter_map(|c| {
      let policy = policy_of(c.id);
      let known = by_street.get(&c.id).unwrap_or(&no_numbers);
      resolution::number_at(input_pt, c.closest_point, known, &c.geometry, &policy)
        .map(|read| (c.id, read))
    })
    .collect()
}

pub(super) fn on_street(
  house_numbers: &house_numbers,
  number: &str,
  street: &admin_area_row,
  policy: &house_number_policy,
) -> Option<house_number_resolution> {
  if street.admin_level != level::street {
    return None;
  }
  let wanted = house_number::recognize(number, policy)?;
  let known = house_numbers
    .numbers_by_admin_level(&[street.id])
    .remove(&street.id)
    .unwrap_or_default();
  let geometry = street.wkb.as_ref()?.geometry();
  resolution::place(&wanted, &known, geometry, policy)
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
