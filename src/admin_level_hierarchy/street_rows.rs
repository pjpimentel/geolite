use geo::{Coord, Distance, Euclidean, Haversine, Length, Line, LineString, Point};
use std::collections::BTreeMap;

use crate::admin_level::course::{
  MAX_TURN_IN_DEGREES, heading_in, heading_out, start_of_last_stretch, turn_between,
};
use crate::admin_level::geometry::projected;
use crate::admin_level::{heading, street_side};

const SHORTEST_ROW_IN_METERS: f64 = 50.0;
const OPPOSITE_TURN_IN_DEGREES: f64 = 135.0;
const MAX_TURN_BETWEEN_KINDS_IN_DEGREES: f64 = 45.0;
const SHARED_STRETCH_OF_CARRIAGEWAYS: f64 = 0.5;

pub(super) struct way<'a> {
  pub id: i64,
  pub lines: &'a [LineString<f64>],
  pub two_way: bool,
  pub street_id: Option<i64>,
}

impl way<'_> {
  fn was_told_apart_from(&self, other: &way) -> bool {
    self.street_id.is_some() && self.street_id == other.street_id
  }

  fn length_in_meters(&self) -> f64 {
    self.lines.iter().map(|line| Haversine.length(line)).sum()
  }

  fn ends(&self) -> impl Iterator<Item = Point<f64>> {
    self
      .lines
      .iter()
      .flat_map(|line| [line.0.first(), line.0.last()])
      .flatten()
      .map(projected)
  }

  fn distance_to(&self, point: Point<f64>) -> f64 {
    self
      .lines
      .iter()
      .flat_map(|line| line.0.windows(2))
      .map(|pair| Euclidean.distance(&point, &Line::new(projected(&pair[0]), projected(&pair[1]))))
      .fold(f64::INFINITY, f64::min)
  }
}

type pair = (usize, usize);

pub(super) struct row {
  pub members: Vec<usize>,
  pub two_way: bool,
}

fn share_a_line(a: &[LineString<f64>], b: &[LineString<f64>]) -> bool {
  a.iter().any(|line| b.contains(line))
}

pub(super) fn is_one_course(
  a: &[LineString<f64>],
  b: &[LineString<f64>],
  reach_in_meters: f64,
) -> bool {
  share_a_line(a, b) || goes_on(a, b, reach_in_meters)
}

fn goes_on(a: &[LineString<f64>], b: &[LineString<f64>], reach_in_meters: f64) -> bool {
  let ends_of_b = ends_drawn_by(b);
  ends_drawn_by(a).iter().any(|from| {
    ends_of_b.iter().any(|to| {
      Haversine.distance(from.at, to.at) <= reach_in_meters
        && turn_between(from.outwards, (-to.outwards.0, -to.outwards.1))
          <= MAX_TURN_BETWEEN_KINDS_IN_DEGREES
    })
  })
}

struct drawn_end {
  at: Point<f64>,
  outwards: (f64, f64),
}

fn ends_drawn_by(lines: &[LineString<f64>]) -> Vec<drawn_end> {
  lines
    .iter()
    .filter(|line| line.0.len() > 1)
    .flat_map(|line| {
      let onwards: Vec<Point<f64>> = line.points().collect();
      let backwards: Vec<Point<f64>> = onwards.iter().rev().copied().collect();
      [onwards, backwards]
    })
    .map(|points| {
      let at = points[points.len() - 1];
      let before = start_of_last_stretch(&points);
      drawn_end {
        at,
        outwards: from_origin(&before.0, &at.0).x_y(),
      }
    })
    .collect()
}

fn go_the_same_way(a: &way, b: &way, reach_in_meters: f64) -> bool {
  if a.two_way != b.two_way || a.was_told_apart_from(b) {
    return false;
  }
  a.two_way || follows(a, b, reach_in_meters) || follows(b, a, reach_in_meters)
}

fn follows(before: &way, after: &way, reach_in_meters: f64) -> bool {
  let drawn = |way: &way| -> Vec<Vec<Point<f64>>> {
    way
      .lines
      .iter()
      .filter(|line| line.0.len() > 1)
      .map(|line| line.points().collect())
      .collect()
  };
  let after = drawn(after);
  drawn(before).iter().any(|from| {
    after.iter().any(|to| {
      Haversine.distance(from[from.len() - 1], to[0]) <= reach_in_meters
        && turn_between(heading_out(from), heading_in(to)) <= MAX_TURN_IN_DEGREES
    })
  })
}

pub(super) fn rows_of(
  ways: &[way],
  nearby: impl Iterator<Item = pair>,
  reach_in_meters: f64,
) -> Vec<row> {
  let mut row_of_way: Vec<usize> = (0..ways.len()).collect();
  let (held, apart): (Vec<pair>, Vec<pair>) =
    nearby.partition(|&(a, b)| share_a_line(ways[a].lines, ways[b].lines));
  // a way extracted again is a line its row already holds: it goes back there and nowhere else
  let mut is_held = vec![false; ways.len()];
  for (a, b) in held {
    let smaller = if ways[a].lines.len() < ways[b].lines.len() { a } else { b };
    is_held[smaller] = true;
    join(&mut row_of_way, a, b);
  }
  for (a, b) in apart {
    if !is_held[a]
      && !is_held[b]
      && row_of_way[a] != row_of_way[b]
      && go_the_same_way(&ways[a], &ways[b], reach_in_meters)
    {
      join(&mut row_of_way, a, b);
    }
  }

  let mut members_of: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
  for (way, &row) in row_of_way.iter().enumerate() {
    members_of.entry(row).or_default().push(way);
  }
  let rows: Vec<row> = members_of
    .into_values()
    .map(|members| row {
      two_way: ways[longest_of(ways, &members)].two_way,
      members,
    })
    .collect();
  let rows = without_scraps(ways, rows);
  if has_two_carriageways(ways, &rows) {
    return rows;
  }
  let every_way: Vec<usize> = (0..ways.len()).collect();
  vec![row {
    two_way: ways[longest_of(ways, &every_way)].two_way,
    members: every_way,
  }]
}

fn has_two_carriageways(ways: &[way], rows: &[row]) -> bool {
  let one_way: Vec<&row> = rows.iter().filter(|row| !row.two_way).collect();
  one_way.iter().enumerate().any(|(at, a)| {
    one_way[at + 1..].iter().any(|b| are_opposite_carriageways(ways, a, b))
  })
}

fn are_opposite_carriageways(ways: &[way], a: &row, b: &row) -> bool {
  let (towards_a, towards_b) = (travelled_by(ways, a).x_y(), travelled_by(ways, b).x_y());
  if turn_between(towards_a, towards_b) < OPPOSITE_TURN_IN_DEGREES {
    return false;
  }
  let Some(origin) = ways[a.members[0]].lines.first().and_then(|line| line.0.first()) else {
    return false;
  };
  let (start_a, end_a) = stretch_along(ways, a, origin, towards_a);
  let (start_b, end_b) = stretch_along(ways, b, origin, towards_a);
  let shared = end_a.min(end_b) - start_a.max(start_b);
  shared >= SHARED_STRETCH_OF_CARRIAGEWAYS * (end_a - start_a).min(end_b - start_b)
}

fn stretch_along(
  ways: &[way],
  row: &row,
  origin: &Coord<f64>,
  towards: (f64, f64),
) -> (f64, f64) {
  row
    .members
    .iter()
    .flat_map(|&member| ways[member].lines)
    .flat_map(|line| &line.0)
    .map(|at| {
      let at = from_origin(origin, at);
      at.x() * towards.0 + at.y() * towards.1
    })
    .fold((f64::INFINITY, f64::NEG_INFINITY), |(start, end), at| (start.min(at), end.max(at)))
}

fn join(row_of_way: &mut [usize], a: usize, b: usize) {
  let (kept, gone) = (row_of_way[a].min(row_of_way[b]), row_of_way[a].max(row_of_way[b]));
  row_of_way.iter_mut().filter(|row| **row == gone).for_each(|row| *row = kept);
}

fn longest_of(ways: &[way], members: &[usize]) -> usize {
  members
    .iter()
    .copied()
    .reduce(|longest, member| {
      if ways[member].length_in_meters() > ways[longest].length_in_meters() {
        member
      } else {
        longest
      }
    })
    .expect("a row has a way")
}

fn without_scraps(ways: &[way], mut rows: Vec<row>) -> Vec<row> {
  let length_of = |row: &row| -> f64 {
    row.members.iter().map(|&member| ways[member].length_in_meters()).sum()
  };
  while rows.len() > 1 {
    let Some((shortest, length)) = rows
      .iter()
      .enumerate()
      .map(|(at, row)| (at, length_of(row)))
      .min_by(|a, b| a.1.total_cmp(&b.1))
    else {
      break;
    };
    if length >= SHORTEST_ROW_IN_METERS {
      break;
    }
    let scrap = rows.remove(shortest);
    let distance_to = |row: &row| -> f64 {
      scrap
        .members
        .iter()
        .flat_map(|&member| ways[member].ends())
        .flat_map(|end| row.members.iter().map(move |&member| ways[member].distance_to(end)))
        .fold(f64::INFINITY, f64::min)
    };
    let nearest = rows
      .iter_mut()
      .min_by(|a, b| {
        (distance_to(a).total_cmp(&distance_to(b))).then(length_of(b).total_cmp(&length_of(a)))
      })
      .expect("another row is left");
    nearest.members.extend(scrap.members);
    nearest.members.sort_unstable();
  }
  rows
}

pub(super) fn sides_of(ways: &[way], rows: &[row]) -> Vec<Option<street_side>> {
  if rows.len() < 2 {
    return rows.iter().map(|_| None).collect();
  }
  let street_id = ways.iter().map(|way| way.id).min().expect("a street has a way");
  let centres: Vec<Point<f64>> = rows.iter().map(|row| centre_of(ways, row)).collect();
  let headings: Vec<Option<heading>> = rows.iter().map(|row| heading_of(ways, row)).collect();
  let along_the_street = reading_order_of(&centres);
  let mut alike: BTreeMap<Option<heading>, Vec<usize>> = BTreeMap::new();
  for (at, &heading) in headings.iter().enumerate() {
    alike.entry(heading).or_default().push(at);
  }
  let mut sides: Vec<Option<street_side>> = headings
    .iter()
    .map(|&heading| {
      Some(street_side {
        street_id,
        heading,
        part: None,
      })
    })
    .collect();
  for (heading, mut same) in alike {
    if same.len() < 2 {
      continue;
    }
    let onward = heading.unwrap_or(along_the_street);
    same.sort_by(|&a, &b| {
      onward
        .progress_of(centres[a])
        .total_cmp(&onward.progress_of(centres[b]))
        .then(a.cmp(&b))
    });
    for (part, at) in (1..).zip(same) {
      if let Some(side) = &mut sides[at] {
        side.part = Some(part);
      }
    }
  }
  sides
}

fn heading_of(ways: &[way], row: &row) -> Option<heading> {
  if row.two_way {
    return None;
  }
  heading::of(travelled_by(ways, row))
}

// `projected` counts x from the greenwich meridian, which bends a direction by almost 60 degrees in
// the americas: a direction is read from a point of the street itself
fn from_origin(origin: &Coord<f64>, at: &Coord<f64>) -> Point<f64> {
  Point::new((at.x - origin.x) * origin.y.to_radians().cos(), at.y - origin.y)
}

fn travelled_by(ways: &[way], row: &row) -> Point<f64> {
  row
    .members
    .iter()
    .flat_map(|&member| ways[member].lines)
    .filter_map(|line| Some(from_origin(line.0.first()?, line.0.last()?)))
    .fold(Point::new(0.0, 0.0), |sum, step| sum + step)
}

fn centre_of(ways: &[way], row: &row) -> Point<f64> {
  let ends: Vec<Point<f64>> =
    row.members.iter().flat_map(|&member| ways[member].ends()).collect();
  let sum = ends.iter().fold(Point::new(0.0, 0.0), |sum, &end| sum + end);
  sum / (ends.len().max(1) as f64)
}

fn reading_order_of(centres: &[Point<f64>]) -> heading {
  let spread = |of: fn(&Point<f64>) -> f64| -> f64 {
    let values = centres.iter().map(of);
    values.clone().fold(f64::NEG_INFINITY, f64::max) - values.fold(f64::INFINITY, f64::min)
  };
  if spread(|centre| centre.x()) >= spread(|centre| centre.y()) {
    heading::east
  } else {
    heading::south
  }
}
