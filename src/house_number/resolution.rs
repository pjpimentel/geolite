use std::cell::OnceCell;

use geo::{Distance, Geometry, Haversine, Point};

use super::axis::street_axis;
use super::policy::house_number_policy;
use super::repository::stored_number;
use super::scenario::house_number_scenario;
use super::value::{house_number, house_number_shape};
use crate::admin_level::geometry::{closest_on_line, outline_of};

// house numbers are precise points; 50m is intentionally tighter than the 100m used for
// streets, which are lines with a broader snap area
const NEAREST_MAX_DISTANCE_IN_METERS: f64 = 50.0;
const REFERENCE_MAX_DISTANCE_FROM_AXIS_IN_METERS: f64 = 100.0;

pub enum house_number_origin {
  osm_node(u64),
  references(Vec<u64>),
  reference { node_id: u64, meters_per_number: f64 },
  constants { meters_per_number: f64 },
}

impl house_number_origin {
  pub fn scenario(&self) -> house_number_scenario {
    match self {
      house_number_origin::osm_node(_) => house_number_scenario::from_osm_data,
      house_number_origin::references(_) => {
        house_number_scenario::presumed_from_multiple_references_from_street
      }
      house_number_origin::reference { .. } => {
        house_number_scenario::presumed_from_one_ref_from_street
      }
      house_number_origin::constants { .. } => house_number_scenario::presumed_from_constants,
    }
  }
}

pub struct house_number_resolution {
  pub number: house_number,
  pub origin: house_number_origin,
  pub point: Point<f64>,
  pub off_the_ruler_in_meters: f64,
}

// a street kept in one row per direction: its numbers are known by every row, and where a row has
// none around the number asked, the whole street is the ruler
pub struct divided_street<'a> {
  known: Vec<stored_number>,
  geometry: &'a Geometry<f64>,
  ruler: OnceCell<Option<scale>>,
}

impl<'a> divided_street<'a> {
  pub fn of(geometry: &'a Geometry<f64>, known: Vec<stored_number>) -> Self {
    divided_street {
      known,
      geometry,
      ruler: OnceCell::new(),
    }
  }

  fn ruler(&self) -> Option<&scale> {
    self.ruler.get_or_init(|| scale::of(self.geometry, &self.known)).as_ref()
  }
}

pub struct numbered_row<'a> {
  pub known: &'a [stored_number],
  pub geometry: &'a Geometry<f64>,
  pub street: Option<&'a divided_street<'a>>,
}

struct reference {
  node_id: u64,
  value: u32,
  chainage: f64,
}

struct scale {
  axis: street_axis,
  references: Vec<reference>,
}

impl scale {
  fn of(geometry: &Geometry<f64>, known: &[stored_number]) -> Option<Self> {
    let axis = street_axis::of(geometry)?;
    Some(scale {
      references: references(known, &axis),
      axis,
    })
  }

  fn numbering(&self, policy: &house_number_policy) -> numbering<'_> {
    numbering {
      references: &self.references,
      axis_length: self.axis.length(),
      meters_per_number: policy.meters_per_number,
    }
  }
}

struct numbering<'a> {
  references: &'a [reference],
  axis_length: f64,
  meters_per_number: f64,
}

impl numbering<'_> {
  fn origin(&self) -> house_number_origin {
    match self.references {
      [] => house_number_origin::constants { meters_per_number: self.meters_per_number },
      [only] => house_number_origin::reference {
        node_id: only.node_id,
        meters_per_number: self.meters_per_number,
      },
      _ => house_number_origin::references(node_ids_of(self.references)),
    }
  }

  fn chainage_of(&self, value: u32) -> f64 {
    let meters = self.meters_per_number;
    match self.references {
      [] => f64::from(value) * meters,
      [only] => {
        only.chainage
          + direction_of(only, self.axis_length, meters)
            * (f64::from(value) - f64::from(only.value))
            * meters
      }
      _ => chainage_of_value(value, self.references),
    }
  }

  fn value_at(&self, chainage: f64) -> f64 {
    let meters = self.meters_per_number;
    match self.references {
      [] => chainage / meters,
      [only] => {
        f64::from(only.value)
          + direction_of(only, self.axis_length, meters) * (chainage - only.chainage) / meters
      }
      _ => value_at_chainage(chainage, self.references),
    }
  }

  fn number_at(&self, chainage: f64) -> house_number {
    house_number::presumed(self.value_at(chainage).round().max(1.0) as u32)
  }
}

fn holds(references: &[reference], value: u32) -> bool {
  match references {
    [lowest, .., highest] => (lowest.value..=highest.value).contains(&value),
    _ => false,
  }
}

fn surround(references: &[reference], along: f64) -> bool {
  references.iter().any(|reference| reference.chainage <= along)
    && references.iter().any(|reference| reference.chainage >= along)
    && references.len() > 1
}

fn closest_on(geometry: &Geometry<f64>, point: &Point<f64>) -> Option<Point<f64>> {
  outline_of(geometry)
    .into_iter()
    .filter_map(|line| closest_on_line(line, point))
    .min_by(|a, b| Haversine.distance(*point, *a).total_cmp(&Haversine.distance(*point, *b)))
}

pub fn place(
  wanted: &house_number,
  row: &numbered_row,
  policy: &house_number_policy,
) -> Option<house_number_resolution> {
  if let Some(stored) = row.known.iter().find(|stored| stored.number == *wanted) {
    return Some(house_number_resolution {
      number: wanted.clone(),
      origin: house_number_origin::osm_node(stored.node_id),
      point: stored.point,
      off_the_ruler_in_meters: 0.0,
    });
  }
  if wanted.shape() == house_number_shape::compound {
    return None;
  }
  let value = wanted.leading_value()?;
  let Some(street) = row.street else {
    return Some(place_along(wanted, value, &scale::of(row.geometry, row.known)?, policy));
  };
  let own = scale::of(row.geometry, &street.known)?;
  if holds(&own.references, value) {
    return Some(place_along(wanted, value, &own, policy));
  }
  let ruler = street.ruler()?;
  if ruler.references.is_empty() && !own.references.is_empty() {
    return Some(place_along(wanted, value, &own, policy));
  }
  let on_the_ruler = place_along(wanted, value, ruler, policy);
  let point = closest_on(row.geometry, &on_the_ruler.point)?;
  let off_the_ruler_in_meters = Haversine.distance(point, on_the_ruler.point);
  if off_the_ruler_in_meters <= REFERENCE_MAX_DISTANCE_FROM_AXIS_IN_METERS {
    return Some(house_number_resolution {
      point,
      off_the_ruler_in_meters,
      ..on_the_ruler
    });
  }
  Some(house_number_resolution {
    off_the_ruler_in_meters,
    ..read_along(point, ruler, policy)
  })
}

fn place_along(
  wanted: &house_number,
  value: u32,
  scale: &scale,
  policy: &house_number_policy,
) -> house_number_resolution {
  let (axis, numbering) = (&scale.axis, scale.numbering(policy));
  let chainage = numbering.chainage_of(value);
  let number = if (0.0..=axis.length()).contains(&chainage) {
    wanted.clone()
  } else {
    numbering.number_at(chainage.clamp(0.0, axis.length()))
  };
  house_number_resolution {
    number,
    origin: numbering.origin(),
    point: axis.point_at(chainage),
    off_the_ruler_in_meters: 0.0,
  }
}

fn read_along(
  on_street: Point<f64>,
  scale: &scale,
  policy: &house_number_policy,
) -> house_number_resolution {
  let numbering = scale.numbering(policy);
  house_number_resolution {
    number: numbering.number_at(scale.axis.chainage_of(&on_street).along),
    origin: numbering.origin(),
    point: on_street,
    off_the_ruler_in_meters: 0.0,
  }
}

pub fn number_at(
  point: Point<f64>,
  on_street: Point<f64>,
  row: &numbered_row,
  policy: &house_number_policy,
) -> Option<house_number_resolution> {
  let known = row.street.map_or(row.known, |street| street.known.as_slice());
  if let Some(stored) = nearest(point, known) {
    return Some(house_number_resolution {
      number: stored.number.clone(),
      origin: house_number_origin::osm_node(stored.node_id),
      point: on_street,
      off_the_ruler_in_meters: 0.0,
    });
  }
  let own = scale::of(row.geometry, known)?;
  let ruler = row
    .street
    .filter(|_| !surround(&own.references, own.axis.chainage_of(&on_street).along))
    .and_then(divided_street::ruler)
    .filter(|ruler| own.references.is_empty() || !ruler.references.is_empty())
    .unwrap_or(&own);
  Some(read_along(on_street, ruler, policy))
}

fn nearest(point: Point<f64>, known: &[stored_number]) -> Option<&stored_number> {
  known
    .iter()
    .filter_map(|stored| {
      let distance = Haversine.distance(point, stored.point);
      (distance <= NEAREST_MAX_DISTANCE_IN_METERS).then_some((stored, distance))
    })
    .min_by(|(_, a), (_, b)| a.total_cmp(b))
    .map(|(stored, _)| stored)
}

fn references(known: &[stored_number], axis: &street_axis) -> Vec<reference> {
  let mut references: Vec<reference> = Vec::new();
  for stored in known {
    if stored.number.shape() == house_number_shape::compound {
      continue;
    }
    let Some(value) = stored.number.leading_value() else {
      continue;
    };
    if references.iter().any(|reference| reference.value == value) {
      continue;
    }
    let at = axis.chainage_of(&stored.point);
    if at.off_axis_in_meters <= REFERENCE_MAX_DISTANCE_FROM_AXIS_IN_METERS {
      references.push(reference {
        node_id: stored.node_id,
        value,
        chainage: at.along,
      });
    }
  }
  references.sort_by_key(|reference| reference.value);
  references
}

fn node_ids_of(references: &[reference]) -> Vec<u64> {
  references.iter().map(|reference| reference.node_id).collect()
}

fn factor_of(references: &[reference]) -> f64 {
  let (lowest, highest) = (&references[0], &references[references.len() - 1]);
  (highest.chainage - lowest.chainage) / f64::from(highest.value - lowest.value)
}

fn direction_of(reference: &reference, axis_length: f64, meters_per_number: f64) -> f64 {
  let as_metres = f64::from(reference.value) * meters_per_number;
  let from_start = (reference.chainage - as_metres).abs();
  let from_end = ((axis_length - reference.chainage) - as_metres).abs();
  if from_start <= from_end { 1.0 } else { -1.0 }
}

fn chainage_of_value(value: u32, references: &[reference]) -> f64 {
  let (lowest, highest) = (&references[0], &references[references.len() - 1]);
  if value <= lowest.value {
    return lowest.chainage + (f64::from(value) - f64::from(lowest.value)) * factor_of(references);
  }
  if value >= highest.value {
    return highest.chainage + (f64::from(value) - f64::from(highest.value)) * factor_of(references);
  }
  let above = references.partition_point(|reference| reference.value <= value);
  let (low, high) = (&references[above - 1], &references[above]);
  low.chainage
    + (high.chainage - low.chainage) * f64::from(value - low.value) / f64::from(high.value - low.value)
}

fn value_at_chainage(chainage: f64, references: &[reference]) -> f64 {
  let mut by_chainage: Vec<&reference> = references.iter().collect();
  by_chainage.sort_by(|a, b| a.chainage.total_cmp(&b.chainage));
  let factor = factor_of(references);
  let beyond = |anchor: &reference| {
    if factor == 0.0 {
      f64::from(anchor.value)
    } else {
      f64::from(anchor.value) + (chainage - anchor.chainage) / factor
    }
  };
  let (first, last) = (by_chainage[0], by_chainage[by_chainage.len() - 1]);
  if chainage <= first.chainage {
    return beyond(first);
  }
  if chainage >= last.chainage {
    return beyond(last);
  }
  let above = by_chainage.partition_point(|reference| reference.chainage <= chainage);
  let (low, high) = (by_chainage[above - 1], by_chainage[above]);
  f64::from(low.value)
    + (f64::from(high.value) - f64::from(low.value)) * (chainage - low.chainage)
      / (high.chainage - low.chainage)
}
