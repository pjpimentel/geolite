use geo::{
  BoundingRect, Closest, ClosestPoint, Contains, Coord, Geometry, Line, LineString, MultiLineString, Point, Polygon,
};
use geozero::ToGeo;
use rstar::{RTree, primitives::GeomWithData};
use rusqlite::types::{Assign, FromSql, FromSqlError, FromSqlResult, ToSql, ValueRef};
use std::collections::{BTreeSet, HashMap, HashSet};

pub struct admin_geometry(pub Geometry<f64>);

impl admin_geometry {
  pub fn geometry(&self) -> &Geometry<f64> {
    &self.0
  }

  pub fn into_geometry(self) -> Geometry<f64> {
    self.0
  }
}

impl From<Geometry<f64>> for admin_geometry {
  fn from(geometry: Geometry<f64>) -> Self {
    Self(geometry)
  }
}

impl FromSql for admin_geometry {
  fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
    let blob = value.as_blob()?;
    match super::twkb::decode(blob) {
      Some(geometry) => Ok(admin_geometry(geometry)),
      None => {
        let preview: Vec<String> = blob.iter().take(16).map(|b| format!("{:02x}", b)).collect();
        eprintln!(
          "warn: admin_geometry: TWKB decode failed ({} bytes, head=[{}]); empty sentinel",
          blob.len(),
          preview.join(" ")
        );
        Ok(admin_geometry(Geometry::GeometryCollection(geo::GeometryCollection(vec![]))))
      }
    }
  }
}

// `geo` names no closest point on a line whose vertices are all one point, which is what a short
// street is once it is rounded: without its vertex the street would leave the coordinate search
pub fn closest_on_line(line: &LineString<f64>, point: &Point<f64>) -> Option<Point<f64>> {
  match line.closest_point(point) {
    Closest::SinglePoint(closest) | Closest::Intersection(closest) => Some(closest),
    Closest::Indeterminate => line.0.first().map(|&vertex| Point(vertex)),
  }
}

pub fn envelope_of(geometry: &Geometry<f64>) -> Option<bounding_box> {
  let rect = geometry.bounding_rect()?;
  Some(bounding_box {
    min_lon: rect.min().x,
    min_lat: rect.min().y,
    max_lon: rect.max().x,
    max_lat: rect.max().y,
  })
}

pub fn approx_eq(a: Coord<f64>, b: Coord<f64>) -> bool {
  (a.x - b.x).abs() < 1e-9 && (a.y - b.y).abs() < 1e-9
}

pub fn assemble_rings(ways: &[LineString<f64>]) -> Vec<LineString<f64>> {
  let mut remaining: Vec<(LineString<f64>, bool)> =
    ways.iter().map(|w| (w.clone(), false)).collect();
  let mut rings: Vec<LineString<f64>> = Vec::new();
  while let Some(start_idx) = remaining.iter().position(|(_, used)| !used) {
    let mut coords: Vec<Coord<f64>> = remaining[start_idx].0.0.clone();
    remaining[start_idx].1 = true;
    while let Some(next) = take_continuation(&mut remaining, *coords.last().unwrap()) {
      coords.extend_from_slice(&next[1..]);
    }
    rings.push(LineString(coords));
  }
  rings
}

fn take_continuation(
  remaining: &mut [(LineString<f64>, bool)],
  tail: Coord<f64>,
) -> Option<Vec<Coord<f64>>> {
  for (ls, used) in remaining.iter_mut() {
    if *used {
      continue;
    }
    let pts = &ls.0;
    if approx_eq(pts[0], tail) {
      *used = true;
      return Some(pts.clone());
    }
    if approx_eq(pts[pts.len() - 1], tail) {
      *used = true;
      let mut rev = pts.clone();
      rev.reverse();
      return Some(rev);
    }
  }
  None
}

pub fn lines_of(geometry: Geometry<f64>) -> Vec<LineString<f64>> {
  let lines = match geometry {
    Geometry::LineString(line) => vec![line],
    Geometry::MultiLineString(lines) => lines.0,
    _ => Vec::new(),
  };
  lines.into_iter().filter(|line| !line.0.is_empty()).collect()
}

fn rings_of(polygon: &Polygon<f64>) -> impl Iterator<Item = &LineString<f64>> {
  std::iter::once(polygon.exterior()).chain(polygon.interiors())
}

pub fn outline_of(geometry: &Geometry<f64>) -> Vec<&LineString<f64>> {
  match geometry {
    Geometry::LineString(line) => vec![line],
    Geometry::MultiLineString(lines) => lines.0.iter().collect(),
    Geometry::Polygon(polygon) => rings_of(polygon).collect(),
    Geometry::MultiPolygon(polygons) => polygons.0.iter().flat_map(rings_of).collect(),
    _ => Vec::new(),
  }
}

const METERS_PER_DEGREE: f64 = 111_320.0;

pub(crate) fn projected(coord: &Coord<f64>) -> Point<f64> {
  Point::new(
    coord.x * coord.y.to_radians().cos() * METERS_PER_DEGREE,
    coord.y * METERS_PER_DEGREE,
  )
}

pub fn nearby_pairs(members: &[Vec<LineString<f64>>], reach_in_meters: f64) -> Vec<(usize, usize)> {
  let mut pairs: BTreeSet<(usize, usize)> = BTreeSet::new();
  let mut pair = |a: usize, b: usize| {
    if a != b {
      pairs.insert((a.min(b), a.max(b)));
    }
  };

  let mut owners: HashMap<(u64, u64), Vec<usize>> = HashMap::new();
  for (member, lines) in members.iter().enumerate() {
    for coord in lines.iter().flat_map(|line| line.0.iter()) {
      let here = owners
        .entry((coord.x.to_bits(), coord.y.to_bits()))
        .or_default();
      here.iter().for_each(|&other| pair(other, member));
      if here.last() != Some(&member) {
        here.push(member);
      }
    }
  }

  let tree = RTree::bulk_load(
    members
      .iter()
      .enumerate()
      .flat_map(|(member, lines)| {
        lines.iter().flat_map(move |line| {
          line.0.windows(2).map(move |pair| {
            GeomWithData::new(Line::new(projected(&pair[0]), projected(&pair[1])), member)
          })
        })
      })
      .collect(),
  );
  for (member, lines) in members.iter().enumerate() {
    for end in lines
      .iter()
      .flat_map(|line| [line.0.first(), line.0.last()])
      .flatten()
    {
      for near in tree.locate_within_distance(projected(end), reach_in_meters * reach_in_meters) {
        pair(near.data, member);
      }
    }
  }
  pairs.into_iter().collect()
}

pub struct merged_way_ids(pub Vec<u64>);

impl ToSql for merged_way_ids {
  fn to_sql(&self, out: Assign<'_>) -> rusqlite::Result<()> {
    out.assign_transient_blob(super::twkb::encode_ids(&self.0))
  }
}

impl FromSql for merged_way_ids {
  fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
    super::twkb::decode_ids(value.as_blob()?)
      .map(Self)
      .ok_or_else(|| FromSqlError::Other("merged_way_ids is not a list of varints".into()))
  }
}

pub fn fold_lines(
  members: impl IntoIterator<Item = Vec<(u64, LineString<f64>)>>,
) -> Option<(Geometry<f64>, merged_way_ids)> {
  let mut folded: HashSet<u64> = HashSet::new();
  let mut way_ids: Vec<u64> = Vec::new();
  let mut lines: Vec<LineString<f64>> = Vec::new();
  for member in members {
    let from = way_ids.len();
    for (way_id, line) in member {
      if !folded.contains(&way_id) {
        way_ids.push(way_id);
        lines.push(line);
      }
    }
    folded.extend(&way_ids[from..]);
  }
  (!lines.is_empty()).then_some((
    Geometry::MultiLineString(MultiLineString(lines)),
    merged_way_ids(way_ids),
  ))
}

#[derive(Clone, Copy)]
pub struct bounding_box {
  pub min_lat: f64,
  pub max_lat: f64,
  pub min_lon: f64,
  pub max_lon: f64,
}

impl bounding_box {
  pub fn covers(&self, point: &Point<f64>) -> bool {
    (self.min_lon..=self.max_lon).contains(&point.x())
      && (self.min_lat..=self.max_lat).contains(&point.y())
  }

  pub fn intersects(&self, other: &bounding_box) -> bool {
    self.min_lon <= other.max_lon
      && self.max_lon >= other.min_lon
      && self.min_lat <= other.max_lat
      && self.max_lat >= other.min_lat
  }

  pub fn intersection(&self, other: &bounding_box) -> Option<bounding_box> {
    self.intersects(other).then(|| bounding_box {
      min_lat: self.min_lat.max(other.min_lat),
      max_lat: self.max_lat.min(other.max_lat),
      min_lon: self.min_lon.max(other.min_lon),
      max_lon: self.max_lon.min(other.max_lon),
    })
  }

  pub fn center(&self) -> Point<f64> {
    Point::new(
      (self.min_lon + self.max_lon) / 2.0,
      (self.min_lat + self.max_lat) / 2.0,
    )
  }
}

#[derive(Clone)]
pub struct bounding_geometry {
  pub wkt: String,
  pub geometry: Geometry<f64>,
  pub envelope: bounding_box,
}

impl bounding_geometry {
  pub fn contains(&self, lat: f64, lon: f64) -> bool {
    self.geometry.contains(&Point::new(lon, lat))
  }
}

// wkt orders "x y" = "lon lat". only an area (polygon/multipolygon) is accepted: the envelope only
// feeds the pre-filter by location, and `contains` is the exact test
pub fn parse_bounding_wkt(s: &str) -> Result<bounding_geometry, String> {
  let geometry = geozero::wkt::Wkt(s)
    .to_geo()
    .map_err(|e| format!("bounding_wkt: invalid wkt: {e}"))?;
  if !matches!(geometry, Geometry::Polygon(_) | Geometry::MultiPolygon(_)) {
    return Err("bounding_wkt: must be a POLYGON or MULTIPOLYGON".to_string());
  }
  let rect = geometry
    .bounding_rect()
    .ok_or("bounding_wkt: empty geometry")?;
  let envelope = bounding_box {
    min_lat: rect.min().y,
    max_lat: rect.max().y,
    min_lon: rect.min().x,
    max_lon: rect.max().x,
  };
  Ok(bounding_geometry {
    wkt: s.to_string(),
    geometry,
    envelope,
  })
}

