use geo::{
  Coord, Geometry, GeometryCollection, LineString, MultiLineString, MultiPoint, MultiPolygon,
  Point, Polygon,
};

pub const OSM_PRECISION: u8 = 7;
const EMPTY: u8 = 0x10;

const POINT: u8 = 1;
const LINE_STRING: u8 = 2;
const POLYGON: u8 = 3;
const MULTI_POINT: u8 = 4;
const MULTI_LINE_STRING: u8 = 5;
const MULTI_POLYGON: u8 = 6;
const COLLECTION: u8 = 7;

pub fn encode(geometry: &Geometry<f64>, precision: u8) -> Vec<u8> {
  let mut writer = writer {
    bytes: Vec::new(),
    precision,
    scale: scale_of(precision),
    last: [0, 0],
  };
  writer.geometry(geometry);
  writer.bytes
}

pub fn decode(blob: &[u8]) -> Option<Geometry<f64>> {
  let mut reader = reader {
    bytes: blob,
    at: 0,
    scale: scale_of(OSM_PRECISION),
    last: [0, 0],
  };
  let geometry = reader.geometry()?;
  (reader.at == blob.len()).then_some(geometry)
}

pub fn encode_ids(ids: &[u64]) -> Vec<u8> {
  let mut writer = writer {
    bytes: Vec::new(),
    precision: 0,
    scale: scale_of(0),
    last: [0, 0],
  };
  ids.iter().for_each(|&id| writer.delta(0, id as i64));
  writer.bytes
}

pub fn decode_ids(blob: &[u8]) -> Option<Vec<u64>> {
  let mut reader = reader {
    bytes: blob,
    at: 0,
    scale: scale_of(0),
    last: [0, 0],
  };
  let mut ids = Vec::new();
  while reader.at < blob.len() {
    ids.push(u64::try_from(reader.delta(0)?).ok()?);
  }
  Some(ids)
}

pub fn scale_of(precision: u8) -> f64 {
  10f64.powi(i32::from(precision))
}

struct writer {
  bytes: Vec<u8>,
  precision: u8,
  scale: f64,
  last: [i64; 2],
}

impl writer {
  fn geometry(&mut self, geometry: &Geometry<f64>) {
    match geometry {
      Geometry::Point(point) => {
        self.header(POINT, false);
        self.coord(point.0);
      }
      Geometry::LineString(line) => self.line_string(line),
      Geometry::Polygon(polygon) => {
        if self.header(POLYGON, polygon.exterior().0.is_empty()) {
          self.rings(polygon);
        }
      }
      Geometry::MultiPoint(points) => {
        if self.header(MULTI_POINT, points.0.is_empty()) {
          self.count(points.0.len());
          points.0.iter().for_each(|point| self.coord(point.0));
        }
      }
      Geometry::MultiLineString(lines) => {
        if self.header(MULTI_LINE_STRING, lines.0.is_empty()) {
          self.count(lines.0.len());
          lines.0.iter().for_each(|line| self.coords(&line.0));
        }
      }
      Geometry::MultiPolygon(polygons) => {
        if self.header(MULTI_POLYGON, polygons.0.is_empty()) {
          self.count(polygons.0.len());
          polygons.0.iter().for_each(|polygon| self.rings(polygon));
        }
      }
      Geometry::GeometryCollection(collection) => {
        if self.header(COLLECTION, collection.0.is_empty()) {
          self.count(collection.0.len());
          for member in &collection.0 {
            self.last = [0, 0];
            self.geometry(member);
          }
        }
      }
      Geometry::Line(line) => self.line_string(&LineString(vec![line.start, line.end])),
      Geometry::Rect(rect) => self.geometry(&Geometry::Polygon(rect.to_polygon())),
      Geometry::Triangle(triangle) => self.geometry(&Geometry::Polygon(triangle.to_polygon())),
    }
  }

  fn line_string(&mut self, line: &LineString<f64>) {
    if self.header(LINE_STRING, line.0.is_empty()) {
      self.coords(&line.0);
    }
  }

  fn header(&mut self, kind: u8, empty: bool) -> bool {
    self.bytes.push(kind | (self.precision << 1) << 4);
    self.bytes.push(if empty { EMPTY } else { 0 });
    !empty
  }

  fn rings(&mut self, polygon: &Polygon<f64>) {
    if polygon.exterior().0.is_empty() {
      return self.count(0);
    }
    self.count(1 + polygon.interiors().len());
    self.coords(&polygon.exterior().0);
    polygon
      .interiors()
      .iter()
      .for_each(|ring| self.coords(&ring.0));
  }

  fn coords(&mut self, coords: &[Coord<f64>]) {
    self.count(coords.len());
    coords.iter().for_each(|coord| self.coord(*coord));
  }

  fn coord(&mut self, coord: Coord<f64>) {
    for (axis, value) in [coord.x, coord.y].into_iter().enumerate() {
      self.delta(axis, (value * self.scale).round() as i64);
    }
  }

  fn delta(&mut self, axis: usize, value: i64) {
    let delta = value - self.last[axis];
    self.varint(((delta << 1) ^ (delta >> 63)) as u64);
    self.last[axis] = value;
  }

  fn count(&mut self, count: usize) {
    self.varint(count as u64);
  }

  fn varint(&mut self, mut value: u64) {
    while value >= 0x80 {
      self.bytes.push((value as u8) | 0x80);
      value >>= 7;
    }
    self.bytes.push(value as u8);
  }
}

struct reader<'a> {
  bytes: &'a [u8],
  at: usize,
  scale: f64,
  last: [i64; 2],
}

impl reader<'_> {
  fn geometry(&mut self) -> Option<Geometry<f64>> {
    let kind = self.byte()?;
    self.scale = (0..=OSM_PRECISION)
      .find(|precision| kind >> 4 == precision << 1)
      .map(scale_of)?;
    let empty = self.byte()? & EMPTY != 0;
    let geometry = match kind & 0x0F {
      POINT if !empty => Geometry::Point(Point(self.coord()?)),
      LINE_STRING if empty => Geometry::LineString(LineString(Vec::new())),
      LINE_STRING => Geometry::LineString(LineString(self.coords()?)),
      POLYGON if empty => Geometry::Polygon(Polygon::new(LineString(Vec::new()), Vec::new())),
      POLYGON => Geometry::Polygon(self.polygon()?),
      MULTI_POINT if empty => Geometry::MultiPoint(MultiPoint(Vec::new())),
      MULTI_POINT => {
        Geometry::MultiPoint(MultiPoint(self.many(|reader| reader.coord().map(Point))?))
      }
      MULTI_LINE_STRING if empty => Geometry::MultiLineString(MultiLineString(Vec::new())),
      MULTI_LINE_STRING => Geometry::MultiLineString(MultiLineString(
        self.many(|reader| reader.coords().map(LineString))?,
      )),
      MULTI_POLYGON if empty => Geometry::MultiPolygon(MultiPolygon(Vec::new())),
      MULTI_POLYGON => Geometry::MultiPolygon(MultiPolygon(self.many(reader::polygon)?)),
      COLLECTION if empty => Geometry::GeometryCollection(GeometryCollection(Vec::new())),
      COLLECTION => Geometry::GeometryCollection(GeometryCollection(self.many(|reader| {
        reader.last = [0, 0];
        reader.geometry()
      })?)),
      _ => return None,
    };
    Some(geometry)
  }

  fn polygon(&mut self) -> Option<Polygon<f64>> {
    let mut rings = self
      .many(|reader| reader.coords().map(LineString))?
      .into_iter();
    let exterior = rings.next().unwrap_or_else(|| LineString(Vec::new()));
    Some(Polygon::new(exterior, rings.collect()))
  }

  fn many<T>(&mut self, mut item: impl FnMut(&mut Self) -> Option<T>) -> Option<Vec<T>> {
    let count = self.count()?;
    let mut items = Vec::with_capacity(count.min(self.bytes.len() - self.at));
    for _ in 0..count {
      items.push(item(self)?);
    }
    Some(items)
  }

  fn coords(&mut self) -> Option<Vec<Coord<f64>>> {
    self.many(reader::coord)
  }

  fn coord(&mut self) -> Option<Coord<f64>> {
    let mut value = [0.0; 2];
    for (axis, slot) in value.iter_mut().enumerate() {
      *slot = self.delta(axis)? as f64 / self.scale;
    }
    Some(Coord {
      x: value[0],
      y: value[1],
    })
  }

  fn delta(&mut self, axis: usize) -> Option<i64> {
    let zigzag = self.varint()?;
    let delta = (zigzag >> 1) as i64 ^ -((zigzag & 1) as i64);
    self.last[axis] = self.last[axis].checked_add(delta)?;
    Some(self.last[axis])
  }

  fn count(&mut self) -> Option<usize> {
    self.varint().and_then(|count| usize::try_from(count).ok())
  }

  fn varint(&mut self) -> Option<u64> {
    let mut value = 0u64;
    for shift in (0..64).step_by(7) {
      let byte = self.byte()?;
      value |= u64::from(byte & 0x7F) << shift;
      if byte < 0x80 {
        return Some(value);
      }
    }
    None
  }

  fn byte(&mut self) -> Option<u8> {
    let byte = *self.bytes.get(self.at)?;
    self.at += 1;
    Some(byte)
  }
}
