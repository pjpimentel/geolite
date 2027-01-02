use crate::admin_level::{admin_levels_at, index_at};
use crate::common::harness::query_at;
use crate::common::query::{level_at, matches};
use crate::extract::{count, extracted, scratch, stage};
use crate::general::world;
use crate::street_merge::{LOWER_WAY, resolved, way, writable};
use geo::{Geometry, LineString};

const EVERY_LEVEL: &str = "2,4,8,10,12";
// the precision of a blob is the high half of its first byte, zigzag: 5 reads as `A`
const AT_THE_PRESET_PRECISION: &str = "SUBSTR(HEX(wkb), 1, 1) = 'A'";
const POINT_OF_THE_SHORT_STREET: &str = "-23.970950,-46.318730";

fn assert_every_shape_is_stored_at_the_preset_precision(s: &scratch) {
  let conn = s.ledger();
  for table in ["admin_levels", "house_numbers"] {
    let every = count(&conn, &format!("SELECT COUNT(*) FROM {table}"));
    assert!(every > 0, "{table} must hold a shape");
    assert_eq!(
      count(
        &conn,
        &format!("SELECT COUNT(*) FROM {table} WHERE {AT_THE_PRESET_PRECISION}")
      ),
      every,
      "{table}"
    );
  }
}

fn coordinates_off_the_grid(conn: &rusqlite::Connection, precision: u8) -> i64 {
  count(
    conn,
    &format!(
      "SELECT COUNT(*) FROM osm_nodes \
       WHERE ROUND(payload ->> 'lat', {precision}) <> payload ->> 'lat' \
       OR ROUND(payload ->> 'lon', {precision}) <> payload ->> 'lon'"
    ),
  )
}

// 00.00. the extraction keeps five decimals of every coordinate when no precision is asked
#[test]
#[ignore]
fn _00_00_the_extraction_keeps_five_decimals_by_default() {
  let s = extracted(world(), "geometry_precision_default", "2", &[]);
  assert_eq!(coordinates_off_the_grid(&s.osm_data(), 5), 0);
}

// 00.01. a precision asked to the extraction is the one of its coordinates, however small
#[test]
#[ignore]
fn _00_01_the_extraction_keeps_the_decimals_asked() {
  for (name, precision) in [("geometry_precision_0", 0), ("geometry_precision_6", 6)] {
    let asked = precision.to_string();
    let s = extracted(world(), name, "2", &["--geometry-precision", &asked]);
    assert_eq!(coordinates_off_the_grid(&s.osm_data(), precision), 0);
    if precision > 0 {
      assert!(coordinates_off_the_grid(&s.osm_data(), precision - 1) > 0);
    }
  }
}

// 00.02. osm has seven decimals, so a precision above that is refused
#[test]
#[ignore]
fn _00_02_a_precision_above_seven_is_refused() {
  let out = world().geolite(&[
    "exec",
    "extract-osm-pbf-data",
    "any.osm.pbf",
    "--geometry-precision",
    "8",
  ]);
  assert_eq!(out.status, 2, "{}", out.stderr);
  assert!(out.stderr.contains("0..=7"), "{}", out.stderr);
}

// 01.00. the streets, the areas and the house numbers are stored at the precision of the preset,
// whatever the extraction kept
#[test]
#[ignore]
fn _01_00_every_shape_is_stored_at_the_precision_of_the_preset() {
  for (name, asked) in [("shapes_from_5", "5"), ("shapes_from_7", "7")] {
    let s = extracted(world(), name, "2", &["--geometry-precision", asked]);
    admin_levels_at(world(), &s.dir, EVERY_LEVEL, &[]);
    stage(world(), &s.dir, &["exec", "extract-osm-house-numbers"]);
    assert_every_shape_is_stored_at_the_preset_precision(&s);
  }
}

// 01.01. a street shorter than the grid is one point repeated, and still answers there
#[test]
#[ignore]
fn _01_01_a_street_rounded_into_one_point_still_answers_there() {
  let w = world();
  let s = resolved(w, "street_of_one_point");
  let point = (-46.318_73, -23.970_95);
  let short = Geometry::LineString(LineString::from(vec![point, point]));
  writable(&s.dir)
    .execute(
      "UPDATE admin_levels SET wkb = ?1 WHERE id = ?2",
      rusqlite::params![crate::common::twkb::encode(&short, 5), way(LOWER_WAY)],
    )
    .expect("failed to shorten a street");
  index_at(w, &s.dir, "addresses");
  index_at(w, &s.dir, "coordinates");

  let answer = query_at(w, &s.dir, POINT_OF_THE_SHORT_STREET);

  assert!(
    matches(&answer)
      .iter()
      .any(|m| level_at(m, 12).is_some_and(|street| street["osm_way_id"] == LOWER_WAY)),
    "{answer}"
  );
}
