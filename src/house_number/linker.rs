use geo::{BoundingRect, Distance, Euclidean, Geometry, LineString, MultiLineString, Point};
use rstar::{AABB, PointDistance, RTree, RTreeObject};
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use super::entity::house_number_link;
use super::repository::candidate_row;
use crate::admin_level::{admin_level_id, level};
use crate::admin_level::geometry::closest_on_line;
use crate::admin_level::repository::street_centre_row;
use crate::admin_level::street_kind;

// approximates the legacy 3x3 grid filter at 0.05° per cell: a candidate further than this from
// the nearest street is skipped
const MAX_MATCH_DEG: f64 = 0.15;
const MAX_MATCH_WITHOUT_KIND_DEG: f64 = 0.005;
const OTHER_KIND_HANDICAP_DEG: f64 = 0.001;

pub(super) struct street {
  id: i64,
  country: Option<&'static str>,
  kind: Option<u8>,
  name: String,
  geometry: MultiLineString<f64>,
  envelope: AABB<[f64; 2]>,
}

impl street {
  pub(super) fn from_geometry(row: &street_centre_row, geometry: &Geometry<f64>) -> Option<Self> {
    let geometry = geometry_to_multilinestring(geometry)?;
    // geometry_to_multilinestring answers Some only when at least one line has a coordinate, and
    // then the bounding rect always exists; skipping the street silently here would hide a data
    // bug, so the invariant is explicit
    let bbox = geometry
      .bounding_rect()
      .expect("a non-empty multilinestring always has a bounding rect");
    Some(Self {
      id: row.id,
      country: row.country_iso_code,
      kind: row.street_kind,
      name: row.name.to_lowercase(),
      geometry,
      envelope: AABB::from_corners([bbox.min().x, bbox.min().y], [bbox.max().x, bbox.max().y]),
    })
  }
}

struct indexed_street {
  data: Arc<street>,
}

impl RTreeObject for indexed_street {
  type Envelope = AABB<[f64; 2]>;
  fn envelope(&self) -> Self::Envelope {
    self.data.envelope
  }
}

impl PointDistance for indexed_street {
  fn distance_2(&self, point: &[f64; 2]) -> f64 {
    let p = Point::new(point[0], point[1]);
    let d = Euclidean.distance(&p, &self.data.geometry);
    d * d
  }
}

pub(super) struct tile_data {
  pub(super) streets: Vec<Arc<street>>,
  pub(super) candidates: Vec<candidate_row>,
}

fn geometry_to_multilinestring(geom: &Geometry<f64>) -> Option<MultiLineString<f64>> {
  let lines: Vec<LineString<f64>> = match geom {
    Geometry::MultiLineString(mls) => mls.0.clone(),
    Geometry::LineString(ls) => vec![ls.clone()],
    Geometry::Polygon(p) => {
      let mut v = vec![p.exterior().clone()];
      v.extend(p.interiors().iter().cloned());
      v
    }
    Geometry::MultiPolygon(mp) => {
      let mut v = Vec::new();
      for p in &mp.0 {
        v.push(p.exterior().clone());
        v.extend(p.interiors().iter().cloned());
      }
      v
    }
    _ => return None,
  };
  if lines.iter().all(|ls| ls.0.is_empty()) {
    return None;
  }
  Some(MultiLineString(lines))
}

fn closest_point_on_geometry(geom: &MultiLineString<f64>, p: &Point<f64>) -> Option<Point<f64>> {
  let mut best: Option<(Point<f64>, f64)> = None;
  for ls in &geom.0 {
    if let Some(cp) = closest_on_line(ls, p) {
      let d = Euclidean.distance(p, &cp);
      if best.is_none_or(|(_, bd)| d < bd) {
        best = Some((cp, d));
      }
    }
  }
  best.map(|(cp, _)| cp)
}

type streets_by_name<'a> = BTreeMap<Option<&'static str>, HashMap<&'a str, Vec<&'a Arc<street>>>>;

fn nearest_named(by_name: &streets_by_name, named: &str, pt: &Point<f64>) -> Option<Arc<street>> {
  by_name
    .iter()
    .flat_map(|(&country, streets)| {
      let (kind, name) = street_kind::stored(named, level::street, country);
      streets
        .get(name.to_lowercase().as_str())
        .into_iter()
        .flatten()
        .filter_map(move |&s| {
          let distance = Euclidean.distance(pt, &s.geometry);
          let same_kind = s.kind == kind;
          let is_the_street = same_kind || distance <= MAX_MATCH_WITHOUT_KIND_DEG;
          let handicap = if same_kind || s.kind.is_none() || kind.is_none() {
            0.0
          } else {
            OTHER_KIND_HANDICAP_DEG
          };
          is_the_street.then_some((distance + handicap, !same_kind, s))
        })
    })
    .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)))
    .map(|(_, _, s)| s.clone())
}

pub(super) fn link_tile(tile: tile_data) -> Vec<house_number_link> {
  let tile_data {
    streets,
    candidates,
  } = tile;

  let mut by_name: streets_by_name = BTreeMap::new();
  for s in &streets {
    by_name
      .entry(s.country)
      .or_default()
      .entry(&s.name)
      .or_default()
      .push(s);
  }

  let indexed: Vec<indexed_street> = streets
    .iter()
    .map(|s| indexed_street { data: s.clone() })
    .collect();
  let tree = RTree::bulk_load(indexed);

  let max_dist_sq = MAX_MATCH_DEG * MAX_MATCH_DEG;

  let mut links: Vec<house_number_link> = Vec::new();
  for c in candidates {
    let pt = Point::new(c.lon, c.lat);
    let mut best: Option<Arc<street>> = c
      .addr_street
      .as_deref()
      .and_then(|named| nearest_named(&by_name, named, &pt));

    if best.is_none()
      && let Some(nearest) = tree.nearest_neighbor([c.lon, c.lat])
      && nearest.distance_2(&[c.lon, c.lat]) <= max_dist_sq
    {
      best = Some(nearest.data.clone());
    }

    if let Some(s) = best
      && let Some(cp) = closest_point_on_geometry(&s.geometry, &pt)
    {
      links.push(house_number_link {
        node_id: c.id,
        street_id: admin_level_id::from_raw(s.id as u64),
        number: c.number,
        point: cp,
      });
    }
  }
  links
}
