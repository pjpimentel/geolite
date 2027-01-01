use std::path::PathBuf;

use crate::admin_level::index_at;
use crate::common::harness::{open_sqlite_at, world};
use crate::extract::{copy_fixture, stage};
use crate::general::world;
use crate::street_merge::{parents_of, way};
use geo::{Coord, Geometry, LineString, MultiPolygon, Polygon, coord};

const COUNTRY: u64 = 1;

pub(crate) fn relation(osm_id: u64) -> i64 {
  ((osm_id << 1) | 1) as i64
}

pub(crate) struct row {
  id: i64,
  relation_id: Option<i64>,
  way_id: Option<i64>,
  level: u8,
  name: &'static str,
  geometry: Geometry<f64>,
}

pub(crate) fn area(
  osm_id: u64,
  level: u8,
  name: &'static str,
  min: [f64; 2],
  max: [f64; 2],
) -> row {
  let ring = LineString(vec![
    coord! { x: min[0], y: min[1] },
    coord! { x: max[0], y: min[1] },
    coord! { x: max[0], y: max[1] },
    coord! { x: min[0], y: max[1] },
    coord! { x: min[0], y: min[1] },
  ]);
  row {
    id: relation(osm_id),
    relation_id: Some(osm_id as i64),
    way_id: None,
    level,
    name,
    geometry: Geometry::MultiPolygon(MultiPolygon(vec![Polygon::new(ring, vec![])])),
  }
}

pub(crate) fn street(osm_id: u64, name: &'static str, points: &[[f64; 2]]) -> row {
  let line: Vec<Coord<f64>> = points.iter().map(|p| coord! { x: p[0], y: p[1] }).collect();
  row {
    id: way(osm_id),
    relation_id: None,
    way_id: Some(osm_id as i64),
    level: 12,
    name,
    geometry: Geometry::LineString(LineString(line)),
  }
}

fn wkb(geometry: &Geometry<f64>) -> Vec<u8> {
  crate::common::twkb::encode(geometry)
}

// the chunk index is the cheapest stage that opens the database for writing, which is what creates
// the schema the synthetic rows go into
pub(crate) fn resolved_at(w: &world, name: &str, rows: &[row]) -> PathBuf {
  const SQL_INSERT: &str = "
    INSERT INTO admin_levels (
      id,
      relation_id,
      way_id,
      admin_level,
      wkb,
      name
    ) VALUES (
      ?1,
      ?2,
      ?3,
      ?4,
      ?5,
      ?6
    )
  ";

  // the base and its schema come from the extraction of the cheapest level, emptied afterwards
  let dir = w.scratch(name);
  let pbf = copy_fixture(w, &dir, "brazil.osm.pbf");
  stage(w, &dir, &["exec", "extract-osm-pbf-blob-chunks", &pbf]);
  stage(w, &dir, &["exec", "extract-osm-pbf-header", &pbf]);
  stage(
    w,
    &dir,
    &["--threads", "2", "exec", "extract-osm-pbf-data", &pbf],
  );
  stage(
    w,
    &dir,
    &["exec", "extract-osm-admin-levels", "--admin-level", "8"],
  );
  {
    let conn = rusqlite::Connection::open(dir.join("br/data.sqlite3"))
      .expect("failed to open the scratch database for writing");
    conn
      .execute_batch("DELETE FROM admin_levels")
      .expect("failed to empty the base");
    for row in rows {
      conn
        .execute(
          SQL_INSERT,
          rusqlite::params![
            row.id,
            row.relation_id,
            row.way_id,
            row.level,
            wkb(&row.geometry),
            row.name
          ],
        )
        .expect("failed to insert a synthetic row");
    }
  }
  index_at(w, &dir, "admin-levels-hierarchy");
  dir
}

fn resolved(w: &world, name: &str, rows: &[row]) -> rusqlite::Connection {
  open_sqlite_at(&resolved_at(w, name, rows).join("br/data.sqlite3"))
}

// 00.00. half of the samples nests an area under a peer of its level: 32 of 65 stay beside it,
// 33 go under it
#[test]
#[ignore]
fn _00_00_half_of_the_samples_nests_an_area_under_a_peer() {
  let w = world();
  let conn = resolved(
    w,
    "hierarchy_nesting_threshold",
    &[
      area(COUNTRY, 2, "Country", [-10.0, -10.0], [20.0, 10.0]),
      area(2, 10, "Beside", [0.0, 0.0], [1.6, 1.6]),
      area(3, 10, "Larger Beside", [-2.0, -2.0], [3.6, 0.75]),
      area(4, 10, "Within", [10.0, 0.0], [11.6, 1.6]),
      area(5, 10, "Larger Around", [8.0, -2.0], [13.6, 0.85]),
    ],
  );

  assert_eq!(
    parents_of(&conn, relation(2)),
    vec![relation(COUNTRY)],
    "four rows of the grid, 32 of 65 samples, inside the peer: beside it"
  );
  assert_eq!(
    parents_of(&conn, relation(4)),
    vec![relation(5)],
    "four rows and the centroid, 33 of 65 samples, inside the peer: under it"
  );
  for larger in [3, 5] {
    assert_eq!(parents_of(&conn, relation(larger)), vec![relation(COUNTRY)]);
  }
}

// 00.01. a tenth of the samples straddles a more general area: 7 of 65 hang the area from the
// city, 6 leave it beside
#[test]
#[ignore]
fn _00_01_a_tenth_of_the_samples_straddles_a_more_general_area() {
  let w = world();
  let conn = resolved(
    w,
    "hierarchy_straddle_threshold",
    &[
      area(COUNTRY, 2, "Country", [-10.0, -10.0], [20.0, 10.0]),
      area(2, 10, "Over The Corner", [0.0, 0.0], [1.6, 1.6]),
      area(3, 8, "City Under Seven Samples", [-2.0, -2.0], [1.4, 0.2]),
      area(4, 10, "Short Of The Corner", [10.0, 0.0], [11.6, 1.6]),
      area(5, 8, "City Under Six Samples", [8.0, -2.0], [10.6, 0.4]),
    ],
  );

  assert_eq!(
    parents_of(&conn, relation(2)),
    vec![relation(3)],
    "seven columns of one row, 7 of 65 samples, inside the city: under it"
  );
  assert_eq!(
    parents_of(&conn, relation(4)),
    vec![relation(COUNTRY)],
    "three columns of two rows, 6 of 65 samples, inside the city: beside it"
  );
  for city in [3, 5] {
    assert_eq!(parents_of(&conn, relation(city)), vec![relation(COUNTRY)]);
  }
}

// 00.02. one sample inside hangs a street from an area, and a border only promotes the street to
// an area more specific than any it entered
#[test]
#[ignore]
fn _00_02_one_sample_inside_hangs_a_street_and_a_border_promotes_only_deeper() {
  let w = world();
  let conn = resolved(
    w,
    "hierarchy_street_threshold",
    &[
      area(COUNTRY, 2, "Country", [-10.0, -10.0], [20.0, 10.0]),
      area(2, 8, "City", [-2.0, -2.0], [5.0, 5.0]),
      area(3, 10, "Entered", [0.0, 0.0], [1.6, 1.6]),
      area(4, 10, "Touched", [1.6, 0.0], [3.2, 1.6]),
      street(
        10,
        "Long Street",
        &[
          [0.8, 0.8],
          [0.8, 4.0],
          [1.0, 4.0],
          [1.2, 4.0],
          [1.4, 4.0],
          [1.6, 4.0],
        ],
      ),
      street(11, "Short Street", &[[0.8, 0.8], [1.6, 0.8]]),
      street(12, "Border Street", &[[-1.0, 0.8], [0.0, 0.8]]),
    ],
  );

  assert_eq!(
    parents_of(&conn, way(10)),
    vec![relation(3)],
    "one of eleven samples inside the neighbourhood is enough"
  );
  assert_eq!(
    parents_of(&conn, way(11)),
    vec![relation(3)],
    "the border of a peer of the neighbourhood entered is only touched"
  );
  assert_eq!(
    parents_of(&conn, way(12)),
    vec![relation(3)],
    "the border of a neighbourhood, deeper than the city entered, promotes the street into it"
  );
}

// 00.03. a neighbourhood over two cities hangs from both, with four columns of its grid in each,
// and a street inside it hangs from the neighbourhood alone
#[test]
#[ignore]
fn _00_03_a_neighbourhood_over_two_cities_hangs_from_both_and_its_street_from_it() {
  let w = world();
  let conn = resolved(
    w,
    "hierarchy_two_cities",
    &[
      area(COUNTRY, 2, "Country", [-10.0, -10.0], [20.0, 10.0]),
      area(2, 8, "City West", [-2.0, -2.0], [0.8, 2.0]),
      area(3, 8, "City East", [0.8, -2.0], [3.6, 2.0]),
      area(4, 10, "Across", [0.0, -1.2], [1.6, 0.4]),
      street(10, "Inner Street", &[[0.4, -0.4], [0.6, -0.4]]),
    ],
  );

  assert_eq!(
    parents_of(&conn, relation(4)),
    vec![relation(2), relation(3)],
    "32 of 65 samples in each city, both past the tenth"
  );
  assert_eq!(parents_of(&conn, way(10)), vec![relation(4)]);
  for city in [2, 3] {
    assert_eq!(parents_of(&conn, relation(city)), vec![relation(COUNTRY)]);
  }
}

// 00.04. a city larger than the boroughs it covers holds them: a borough with half of its samples
// inside is a part of the city, and one that keeps most of itself outside is beside it
#[test]
#[ignore]
fn _00_04_a_borough_much_smaller_than_the_city_is_a_part_of_it() {
  let w = world();
  let conn = resolved(
    w,
    "hierarchy_part_of_a_city",
    &[
      area(COUNTRY, 2, "Country", [-10.0, -10.0], [20.0, 10.0]),
      area(2, 4, "State", [-5.0, -5.0], [15.0, 9.0]),
      area(3, 8, "City", [0.0, 0.0], [8.0, 4.0]),
      area(4, 6, "Small Borough", [0.0, 0.0], [2.0, 2.0]),
      area(5, 6, "Large Borough", [4.0, 0.0], [8.0, 2.0]),
      area(6, 6, "Outer Borough", [7.0, 2.0], [11.0, 4.0]),
      area(7, 10, "Neighbourhood", [0.5, 0.5], [1.5, 1.5]),
      street(10, "Street", &[[0.8, 0.8], [1.2, 0.8]]),
    ],
  );

  assert_eq!(parents_of(&conn, relation(3)), vec![relation(2)]);
  for borough in [4, 5] {
    assert_eq!(parents_of(&conn, relation(borough)), vec![relation(3)]);
  }
  assert_eq!(parents_of(&conn, relation(6)), vec![relation(2)]);
  assert_eq!(parents_of(&conn, relation(7)), vec![relation(4)]);
  assert_eq!(parents_of(&conn, way(10)), vec![relation(7)]);
}

// 00.05. a city of two states stays under its municipalities, which tell the state of a street
#[test]
#[ignore]
fn _00_05_a_city_of_two_states_stays_under_its_municipalities() {
  let w = world();
  let conn = resolved(
    w,
    "hierarchy_city_of_two_states",
    &[
      area(COUNTRY, 2, "Country", [-10.0, -10.0], [20.0, 10.0]),
      area(2, 4, "West State", [-5.0, -5.0], [4.0, 9.0]),
      area(3, 4, "East State", [4.0, -5.0], [15.0, 9.0]),
      area(4, 8, "City", [0.0, 0.0], [8.0, 4.0]),
      area(5, 6, "West Municipality", [1.0, 0.0], [4.0, 4.0]),
      area(6, 6, "East Municipality", [4.0, 0.0], [7.0, 4.0]),
    ],
  );

  assert_eq!(
    parents_of(&conn, relation(4)),
    vec![relation(5), relation(6)]
  );
  assert_eq!(parents_of(&conn, relation(5)), vec![relation(2)]);
  assert_eq!(parents_of(&conn, relation(6)), vec![relation(3)]);
}

// 00.06. a street traced over the border of two parts of a city belongs to both, and one that enters
// a part is not promoted to the part it only touches
#[test]
#[ignore]
fn _00_06_a_street_on_the_border_of_two_parts_of_a_city_belongs_to_both() {
  let w = world();
  let conn = resolved(
    w,
    "hierarchy_border_of_two_parts",
    &[
      area(COUNTRY, 2, "Country", [-10.0, -10.0], [20.0, 10.0]),
      area(2, 4, "State", [-5.0, -5.0], [15.0, 9.0]),
      area(3, 8, "City", [0.0, 0.0], [8.0, 4.0]),
      area(4, 5, "West Part", [1.0, 1.0], [3.0, 3.0]),
      area(5, 5, "East Part", [3.0, 1.0], [5.0, 3.0]),
      street(10, "Border Street", &[[3.0, 1.5], [3.0, 2.5]]),
      street(11, "West Street", &[[2.0, 2.0], [3.0, 2.0]]),
    ],
  );

  assert_eq!(parents_of(&conn, way(10)), vec![relation(4), relation(5)]);
  assert_eq!(parents_of(&conn, way(11)), vec![relation(4)]);
}
