#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct admin_level_id(u64);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum osm_element_kind {
  way,
  relation,
}

impl admin_level_id {
  pub fn from_way(osm_id: u64) -> Self {
    Self(osm_id << 1)
  }

  pub fn from_relation(osm_id: u64) -> Self {
    Self((osm_id << 1) | 1)
  }

  pub fn from_raw(raw: u64) -> Self {
    Self(raw)
  }

  pub fn raw(self) -> u64 {
    self.0
  }

  pub fn kind(self) -> osm_element_kind {
    if self.0 & 1 == 1 {
      osm_element_kind::relation
    } else {
      osm_element_kind::way
    }
  }

  pub fn osm_id(self) -> u64 {
    self.0 >> 1
  }

  pub fn relation_id(self) -> Option<u64> {
    (self.kind() == osm_element_kind::relation).then(|| self.osm_id())
  }

  pub fn way_id(self) -> Option<u64> {
    (self.kind() == osm_element_kind::way).then(|| self.osm_id())
  }
}
