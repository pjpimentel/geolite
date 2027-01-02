use crate::common::harness::{decode_wkb, world};
use crate::quality::country_of;
use geo::Geometry;
use rusqlite::Connection;

pub(crate) const REGENERATE: &str =
  "the fixture changed; regenerate deliberately and update the constants";

pub(crate) fn world() -> &'static world {
  country_of("br").world()
}

// the packed ids of `admin_level::id`: a way is its osm id shifted left, a relation has the low bit
pub(crate) fn way(osm_id: u64) -> i64 {
  (osm_id << 1) as i64
}

pub(crate) fn geometry_of(conn: &Connection, id: i64) -> Geometry<f64> {
  let wkb: Vec<u8> = conn
    .query_row("SELECT wkb FROM admin_levels WHERE id = ?1", [id], |r| {
      r.get(0)
    })
    .unwrap_or_else(|e| panic!("no admin_levels row {id}: {e}"));
  decode_wkb(&wkb)
}
