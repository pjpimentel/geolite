use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashSet};

use geo::{Distance, Geometry, Haversine, Length, LineString, Point};

use crate::admin_level::course::{MAX_TURN_IN_DEGREES, heading_in, heading_out, turn_between};
use crate::admin_level::geometry::{outline_of, projected};

const JOIN_REACH_IN_METERS: f64 = 20.0;

pub struct chainage {
  pub along: f64,
  pub off_axis_in_meters: f64,
}

pub struct street_axis {
  vertices: Vec<Point<f64>>,
  chainages: Vec<f64>,
}

impl street_axis {
  pub fn of(geometry: &Geometry<f64>) -> Option<Self> {
    let lines: Vec<&LineString<f64>> = outline_of(geometry)
      .into_iter()
      .filter(|line| line.0.len() >= 2)
      .collect();
    if lines.is_empty() {
      return None;
    }
    let axis = Self::through(join(&lines));
    let longest = lines.iter().copied().reduce(|longest, line| {
      if Haversine.length(line) > Haversine.length(longest) { line } else { longest }
    })?;
    let (first, last) = (longest.points().next()?, longest.points().next_back()?);
    if axis.chainage_of(&first).along <= axis.chainage_of(&last).along {
      return Some(axis);
    }
    Some(Self::through(axis.vertices.into_iter().rev().collect()))
  }

  fn through(vertices: Vec<Point<f64>>) -> Self {
    let mut chainages = Vec::with_capacity(vertices.len());
    let mut along = 0.0;
    for (index, vertex) in vertices.iter().enumerate() {
      if index > 0 {
        along += Haversine.distance(vertices[index - 1], *vertex);
      }
      chainages.push(along);
    }
    Self {
      vertices,
      chainages,
    }
  }

  pub fn length(&self) -> f64 {
    self.chainages.last().copied().unwrap_or(0.0)
  }

  pub fn chainage_of(&self, point: &Point<f64>) -> chainage {
    let mut nearest = chainage {
      along: 0.0,
      off_axis_in_meters: f64::INFINITY,
    };
    for (index, pair) in self.vertices.windows(2).enumerate() {
      let fraction = fraction_along(pair[0], pair[1], point);
      let off_axis_in_meters = Haversine.distance(*point, between(pair[0], pair[1], fraction));
      if off_axis_in_meters < nearest.off_axis_in_meters {
        let (from, to) = (self.chainages[index], self.chainages[index + 1]);
        nearest = chainage {
          along: from + (to - from) * fraction,
          off_axis_in_meters,
        };
      }
    }
    nearest
  }

  pub fn point_at(&self, along: f64) -> Point<f64> {
    let along = along.clamp(0.0, self.length());
    let index = self
      .chainages
      .partition_point(|&chainage| chainage <= along)
      .saturating_sub(1)
      .min(self.vertices.len() - 2);
    let (from, to) = (self.chainages[index], self.chainages[index + 1]);
    let fraction = if to > from { (along - from) / (to - from) } else { 0.0 };
    between(self.vertices[index], self.vertices[index + 1], fraction)
  }
}

fn between(a: Point<f64>, b: Point<f64>, fraction: f64) -> Point<f64> {
  Point::new(
    a.x() + (b.x() - a.x()) * fraction,
    a.y() + (b.y() - a.y()) * fraction,
  )
}

fn fraction_along(a: Point<f64>, b: Point<f64>, point: &Point<f64>) -> f64 {
  let (a, b, p) = (projected(&a.0), projected(&b.0), projected(&point.0));
  let (dx, dy) = (b.x() - a.x(), b.y() - a.y());
  let squared = dx * dx + dy * dy;
  if squared == 0.0 {
    return 0.0;
  }
  (((p.x() - a.x()) * dx + (p.y() - a.y()) * dy) / squared).clamp(0.0, 1.0)
}

struct piece {
  points: Vec<Point<f64>>,
  length_in_millimeters: u64,
  heading_in: (f64, f64),
  heading_out: (f64, f64),
}

impl piece {
  fn of(points: Vec<Point<f64>>, length_in_millimeters: u64) -> Self {
    Self {
      heading_in: heading_in(&points),
      heading_out: heading_out(&points),
      points,
      length_in_millimeters,
    }
  }
}

struct step {
  to: usize,
  millimeters: u64,
}

struct walk {
  millimeters: Vec<Option<u64>>,
  previous: Vec<Option<usize>>,
}

impl walk {
  fn route_to(&self, target: usize) -> Vec<usize> {
    let mut route = vec![target];
    while let Some(previous) = self.previous[route[route.len() - 1]] {
      route.push(previous);
    }
    route.reverse();
    route
  }
}

struct stretch {
  spread: u64,
  walked: u64,
  route: Vec<usize>,
}

fn join(lines: &[&LineString<f64>]) -> Vec<Point<f64>> {
  let pieces = both_ways(lines);
  if pieces.is_empty() {
    return lines[0].points().collect();
  }
  longest_stretch(&pieces)
    .into_iter()
    .flat_map(|index| pieces[index].points.iter().copied())
    .collect()
}

fn both_ways(lines: &[&LineString<f64>]) -> Vec<piece> {
  let mut pieces = Vec::with_capacity(lines.len() * 2);
  for line in lines {
    let length = in_millimeters(Haversine.length(*line));
    if length == 0 {
      continue;
    }
    pieces.push(piece::of(line.points().collect(), length));
    pieces.push(piece::of(line.points().rev().collect(), length));
  }
  pieces
}

fn other_way(index: usize) -> usize {
  index ^ 1
}

fn longest_stretch(pieces: &[piece]) -> Vec<usize> {
  let touching = touching_ends(pieces);
  let any_way: Vec<Vec<step>> = (0..pieces.len())
    .map(|end| {
      let along = step {
        to: other_way(end),
        millimeters: pieces[end].length_in_millimeters,
      };
      let across = touching[end].iter().map(|&(to, millimeters)| step { to, millimeters });
      std::iter::once(along).chain(across).collect()
    })
    .collect();
  let without_turning_back: Vec<Vec<step>> = (0..pieces.len())
    .map(|index| {
      touching[other_way(index)]
        .iter()
        .filter(|(next, _)| {
          let turn = turn_between(pieces[index].heading_out, pieces[*next].heading_in);
          turn <= MAX_TURN_IN_DEGREES
        })
        .map(|&(to, gap)| step {
          to,
          millimeters: gap + pieces[to].length_in_millimeters,
        })
        .collect()
    })
    .collect();
  let mut longest = stretch {
    spread: 0,
    walked: u64::MAX,
    route: vec![0],
  };
  for start in 0..pieces.len() {
    let spreads = shortest_walk(&any_way, start, 0).millimeters;
    let mut targets: Vec<(u64, usize)> = (0..pieces.len())
      .filter_map(|target| Some((spreads[other_way(target)]?, target)))
      .filter(|&(spread, _)| spread >= longest.spread)
      .collect();
    if targets.is_empty() {
      continue;
    }
    targets.sort_unstable_by_key(|&(spread, target)| (Reverse(spread), target));
    let walk = shortest_walk(
      &without_turning_back,
      start,
      pieces[start].length_in_millimeters,
    );
    for (spread, target) in targets {
      if spread < longest.spread {
        break;
      }
      let Some(walked) = walk.millimeters[target] else {
        continue;
      };
      if spread == longest.spread && walked >= longest.walked {
        continue;
      }
      let route = walk.route_to(target);
      if !walks_a_piece_twice(&route) {
        longest = stretch {
          spread,
          walked,
          route,
        };
      }
    }
  }
  longest.route
}

fn touching_ends(pieces: &[piece]) -> Vec<Vec<(usize, u64)>> {
  let mut touching: Vec<Vec<(usize, u64)>> = pieces.iter().map(|_| Vec::new()).collect();
  for a in 0..pieces.len() {
    for b in a + 1..pieces.len() {
      if b == other_way(a) {
        continue;
      }
      let gap = Haversine.distance(pieces[a].points[0], pieces[b].points[0]);
      if gap <= JOIN_REACH_IN_METERS {
        touching[a].push((b, in_millimeters(gap)));
        touching[b].push((a, in_millimeters(gap)));
      }
    }
  }
  touching
}

fn shortest_walk(steps: &[Vec<step>], start: usize, already_walked: u64) -> walk {
  let mut walk = walk {
    millimeters: vec![None; steps.len()],
    previous: vec![None; steps.len()],
  };
  walk.millimeters[start] = Some(already_walked);
  let mut frontier = BinaryHeap::from([Reverse((already_walked, start))]);
  while let Some(Reverse((walked, from))) = frontier.pop() {
    if walk.millimeters[from].is_some_and(|shortest| shortest < walked) {
      continue;
    }
    for step in &steps[from] {
      let walked = walked + step.millimeters;
      if walk.millimeters[step.to].is_none_or(|shortest| walked < shortest) {
        walk.millimeters[step.to] = Some(walked);
        walk.previous[step.to] = Some(from);
        frontier.push(Reverse((walked, step.to)));
      }
    }
  }
  walk
}

fn walks_a_piece_twice(route: &[usize]) -> bool {
  let walked: HashSet<usize> = route.iter().copied().collect();
  route.iter().any(|&index| walked.contains(&other_way(index)))
}

fn in_millimeters(meters: f64) -> u64 {
  (meters * 1000.0).round() as u64
}
