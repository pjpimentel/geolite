use geo::{Distance, Haversine, Point};

use super::geometry::projected;

pub(crate) const MAX_TURN_IN_DEGREES: f64 = 90.0;
const HEADING_SAMPLE_IN_METERS: f64 = 30.0;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum heading {
  north,
  east,
  south,
  west,
}

const CLOCKWISE: [heading; 4] = [heading::north, heading::east, heading::south, heading::west];

impl heading {
  pub fn of(travelled: Point<f64>) -> Option<Self> {
    if travelled.x() == 0.0 && travelled.y() == 0.0 {
      return None;
    }
    let quarters = travelled.x().atan2(travelled.y()).to_degrees() / 90.0;
    Some(CLOCKWISE[quarters.round().rem_euclid(4.0) as usize])
  }

  pub fn value(self) -> u8 {
    self as u8
  }

  pub fn from_value(value: u8) -> Option<Self> {
    CLOCKWISE.get(usize::from(value)).copied()
  }

  pub fn progress_of(self, at: Point<f64>) -> f64 {
    match self {
      heading::north => at.y(),
      heading::east => at.x(),
      heading::south => -at.y(),
      heading::west => -at.x(),
    }
  }
}

pub(crate) fn heading_out(points: &[Point<f64>]) -> (f64, f64) {
  vector(start_of_last_stretch(points), points[points.len() - 1])
}

pub(crate) fn start_of_last_stretch(points: &[Point<f64>]) -> Point<f64> {
  let mut walked = 0.0;
  let mut index = points.len() - 1;
  while index > 0 && walked < HEADING_SAMPLE_IN_METERS {
    walked += Haversine.distance(points[index - 1], points[index]);
    index -= 1;
  }
  points[index]
}

pub(crate) fn heading_in(points: &[Point<f64>]) -> (f64, f64) {
  let mut walked = 0.0;
  let mut index = 0;
  while index < points.len() - 1 && walked < HEADING_SAMPLE_IN_METERS {
    walked += Haversine.distance(points[index], points[index + 1]);
    index += 1;
  }
  vector(points[0], points[index])
}

fn vector(from: Point<f64>, to: Point<f64>) -> (f64, f64) {
  let (from, to) = (projected(&from.0), projected(&to.0));
  (to.x() - from.x(), to.y() - from.y())
}

pub(crate) fn turn_between(a: (f64, f64), b: (f64, f64)) -> f64 {
  let (length_a, length_b) = (a.0.hypot(a.1), b.0.hypot(b.1));
  if length_a == 0.0 || length_b == 0.0 {
    return 0.0;
  }
  ((a.0 * b.0 + a.1 * b.1) / (length_a * length_b))
    .clamp(-1.0, 1.0)
    .acos()
    .to_degrees()
}
