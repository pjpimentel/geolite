#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum osm_tag {
  name,
  place,
  highway,
  building,
  postal_code,
  addr_postcode,
  road_ref,
  oneway,
  junction,
}

impl osm_tag {
  pub fn key(self) -> &'static str {
    match self {
      osm_tag::name => "name",
      osm_tag::place => "place",
      osm_tag::highway => "highway",
      osm_tag::building => "building",
      osm_tag::postal_code => "postal_code",
      osm_tag::addr_postcode => "addr:postcode",
      osm_tag::road_ref => "ref",
      osm_tag::oneway => "oneway",
      osm_tag::junction => "junction",
    }
  }

  pub fn json_path(self) -> String {
    json_path_of(self.key())
  }
}

pub const POST_CODE: &[osm_tag] = &[osm_tag::postal_code, osm_tag::addr_postcode];
pub const ROAD_REF: &[osm_tag] = &[osm_tag::road_ref];
pub const ONEWAY: &[osm_tag] = &[osm_tag::oneway];
pub const JUNCTION: &[osm_tag] = &[osm_tag::junction];

pub fn json_path_of(key: &str) -> String {
  format!("$.tags.\"{key}\"")
}

pub fn is_valid_key(key: &str) -> bool {
  !key.is_empty()
    && key
      .chars()
      .all(|c| c.is_ascii_alphanumeric() || c == ':' || c == '-' || c == '_')
}
