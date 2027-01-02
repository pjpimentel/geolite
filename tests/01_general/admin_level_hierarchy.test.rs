use std::path::PathBuf;

use crate::admin_level::index_at;
use crate::common::harness::{open_sqlite_at, world};
use crate::common::query::{first, level_at, matches, name_at};
use crate::extract::{REGENERATE, copy_fixture, stage};
use crate::general::world;
use crate::street_merge::{EMBARE, GUARUJA, JOSE_MENINO, SAO_PAULO, geometry_of, parents_of, way};
use geo::{Coord, Geometry, LineString, MultiPolygon, Polygon, coord};
use rusqlite::Connection;

const COUNTRY: u64 = 1;

const BRASIL: i64 = 118_941;
const SANTOS: i64 = 596_885;
const CUBATAO: i64 = 596_875;
const APARECIDA: i64 = 8_148_001;
const BOQUEIRAO: i64 = 8_565_761;
const MARAPE: i64 = 8_565_773;
const MONTE_CABRAO: i64 = 2_446_148_556;
const RANGONI_ROAD: i64 = 63_176_392;
const STATES: usize = 27;
const PLACE_WAYS: usize = 22;

pub(crate) fn relation(osm_id: u64) -> i64 {
  ((osm_id << 1) | 1) as i64
}

pub(crate) struct row {
  id: i64,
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
    level,
    name,
    geometry: Geometry::MultiPolygon(MultiPolygon(vec![Polygon::new(ring, vec![])])),
  }
}

pub(crate) fn street(osm_id: u64, name: &'static str, points: &[[f64; 2]]) -> row {
  let line: Vec<Coord<f64>> = points.iter().map(|p| coord! { x: p[0], y: p[1] }).collect();
  row {
    id: way(osm_id),
    level: 12,
    name,
    geometry: Geometry::LineString(LineString(line)),
  }
}

fn wkb(geometry: &Geometry<f64>) -> Vec<u8> {
  crate::common::twkb::encode(geometry, crate::common::twkb::OSM_PRECISION)
}

// the chunk index is the cheapest stage that opens the database for writing, which is what creates
// the schema the synthetic rows go into
pub(crate) fn resolved_at(w: &world, name: &str, rows: &[row]) -> PathBuf {
  const SQL_INSERT: &str = "
    INSERT INTO admin_levels (
      id,
      admin_level,
      wkb,
      name
    ) VALUES (
      ?1,
      ?2,
      ?3,
      ?4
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
          rusqlite::params![row.id, row.level, wkb(&row.geometry), row.name],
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

// the paths the domain enumerates, climbed here from the edges: most specific first, one per
// parent, and an empty path for a root
fn paths_of(conn: &Connection, id: i64) -> Vec<Vec<i64>> {
  let parents = parents_of(conn, id);
  if parents.is_empty() {
    assert!(
      has_row(conn, id),
      "no hierarchy row for {id}: a resolved area always has one"
    );
    return vec![vec![]];
  }
  let mut paths: Vec<Vec<i64>> = Vec::new();
  for parent in parents {
    for tail in paths_of(conn, parent) {
      let mut path = vec![parent];
      path.extend(tail);
      paths.push(path);
    }
  }
  paths
}

fn has_row(conn: &Connection, id: i64) -> bool {
  conn
    .query_row(
      "SELECT COUNT(*) FROM admin_levels_edges WHERE admin_level_id = ?1",
      [id],
      |r| r.get::<_, i64>(0),
    )
    .expect("failed to count the rows of an area")
    > 0
}

fn names_of(conn: &Connection, path: &[i64]) -> Vec<String> {
  path
    .iter()
    .map(|id| {
      conn
        .query_row("SELECT name FROM admin_levels WHERE id = ?1", [id], |r| {
          r.get(0)
        })
        .unwrap_or_else(|e| panic!("no admin_levels row {id}: {e}"))
    })
    .collect()
}

// the label is composed at query time now, so the query is where it is read
fn friendly_name(query: &str) -> String {
  first(&world().run(&[query]))["friendly_name"]
    .as_str()
    .expect("a match must carry a friendly name")
    .to_string()
}

fn ids_where(conn: &Connection, sql: &str) -> Vec<i64> {
  conn
    .prepare(sql)
    .expect("failed to prepare")
    .query_map([], |r| r.get(0))
    .expect("failed to query")
    .map(|r| r.expect("failed to read an id"))
    .collect()
}

fn street_way_of(m: &serde_json::Value) -> u64 {
  level_at(m, 12)
    .and_then(|a| a["osm_way_id"].as_u64())
    .unwrap_or_else(|| panic!("the top match must be a street: {m}"))
}

// 01.00. a closed place way becomes a polygon, a clipped boundary stays lines
#[test]
#[ignore]
fn _01_00_a_place_way_closes_into_a_polygon_and_a_clipped_boundary_stays_a_line() {
  let conn = world().open_sqlite();
  let place_ways = ids_where(
    &conn,
    "SELECT id FROM admin_levels WHERE admin_level = 10 AND id & 1 = 0",
  );
  assert_eq!(place_ways.len(), PLACE_WAYS, "{REGENERATE}");
  assert!(
    place_ways.contains(&way(1_223_042_714)),
    "Alemoa is a place way"
  );
  for id in &place_ways {
    assert!(
      matches!(geometry_of(&conn, *id), Geometry::MultiPolygon(_)),
      "place way {id} did not close into a polygon"
    );
  }
  assert!(
    matches!(geometry_of(&conn, CUBATAO), Geometry::MultiLineString(_)),
    "Cubatão is clipped by the extract and never closes"
  );
}

// 01.01. the post code of the way is kept, and the label ends with it
#[test]
#[ignore]
fn _01_01_a_street_keeps_the_post_code_of_its_way_and_its_label_ends_with_it() {
  let conn = world().open_sqlite();
  let post_code: Option<String> = conn
    .query_row(
      "SELECT post_code FROM admin_levels WHERE id = ?1",
      [way(48_458_023)],
      |r| r.get(0),
    )
    .expect("the avenue must be extracted");
  assert_eq!(post_code.as_deref(), Some("11380-500"), "{REGENERATE}");
  assert_eq!(
    friendly_name("11380-500"),
    "Avenida Monteiro Lobato (sentido sul), São Paulo, Brasil, 11380-500"
  );
  let with_post_code = ids_where(
    &conn,
    "SELECT id FROM admin_levels WHERE admin_level = 12 AND post_code IS NOT NULL",
  );
  assert!(with_post_code.len() > 10, "{REGENERATE}");
}

// 01.02. the id of a row packs the osm element it comes from, a way for every street and
// a relation for every area but the neighbourhoods, which come from both
#[test]
#[ignore]
fn _01_02_every_row_carries_one_origin_packed_in_its_id() {
  let conn = world().open_sqlite();
  for (sql, broken) in [
    (
      "SELECT COUNT(*) FROM admin_levels WHERE admin_level = 12 AND (id & 1) = 1",
      "streets that come from a relation",
    ),
    (
      "SELECT COUNT(*) FROM admin_levels WHERE admin_level < 10 AND (id & 1) = 0",
      "boundaries that come from a way",
    ),
  ] {
    let count: i64 = conn
      .query_row(sql, [], |r| r.get(0))
      .expect("failed to count");
    assert_eq!(count, 0, "{broken}");
  }
}

// 01.03. a boundary whose ring closes is stored as an area, under its own level and name
#[test]
#[ignore]
fn _01_03_a_boundary_that_closes_is_an_area_under_its_level_and_name() {
  const SQL_SELECT_BOUNDARY: &str = "
    SELECT
      admin_level,
      name
    FROM admin_levels
    WHERE id = ?1
  ";

  let conn = world().open_sqlite();
  for (id, level, name) in [
    (BRASIL, 2, "Brasil"),
    (SAO_PAULO, 4, "São Paulo"),
    (SANTOS, 8, "Santos"),
  ] {
    let stored: (u8, String) = conn
      .query_row(SQL_SELECT_BOUNDARY, [id], |r| Ok((r.get(0)?, r.get(1)?)))
      .unwrap_or_else(|e| panic!("{name} is missing from admin_levels: {e}"));
    assert_eq!(stored, (level, name.to_string()));
    assert!(
      matches!(geometry_of(&conn, id), Geometry::MultiPolygon(_)),
      "{name} is not polygonal: its ring did not close"
    );
  }
}

// 02.00. the country is the root, and every state hangs from it alone
#[test]
#[ignore]
fn _02_00_the_country_is_the_root_and_every_state_hangs_from_it() {
  let conn = world().open_sqlite();
  assert_eq!(paths_of(&conn, BRASIL), vec![Vec::<i64>::new()]);

  let states: Vec<i64> = ids_where(
    &conn,
    "SELECT id FROM admin_levels WHERE admin_level = 4 ORDER BY name",
  );
  assert_eq!(states.len(), STATES, "{REGENERATE}");
  for id in states {
    assert_eq!(paths_of(&conn, id), vec![vec![BRASIL]]);
  }
}

// 02.01. a boundary that never closed cannot contain anything
#[test]
#[ignore]
fn _02_01_a_clipped_city_never_becomes_an_ancestor() {
  let conn = world().open_sqlite();
  assert!(
    matches!(geometry_of(&conn, CUBATAO), Geometry::MultiLineString(_)),
    "Cubatão is clipped by the extract; {REGENERATE}"
  );
  assert_eq!(
    paths_of(&conn, way(169_924_327)),
    vec![vec![SAO_PAULO, BRASIL]],
    "the street in Cubatão attaches to the state, skipping its city"
  );
}

// 02.02. segments with one name under labels of their own
#[test]
#[ignore]
fn _02_02_homonyms_get_ancestries_that_tell_them_apart() {
  let conn = world().open_sqlite();
  let segments = ids_where(
    &conn,
    "SELECT id FROM admin_levels WHERE name = 'Castro Alves' AND street_kind = 0 ORDER BY id",
  );
  let mut ancestries: Vec<String> = segments
    .iter()
    .flat_map(|&id| paths_of(&conn, id))
    .map(|path| names_of(&conn, &path).join(", "))
    .collect();
  ancestries.sort_unstable();
  ancestries.dedup();

  assert_eq!(
    ancestries,
    vec![
      "Embaré, Santos, São Paulo, Brasil",
      "Guarujá, São Paulo, Brasil",
      "São Paulo, Brasil",
    ],
    "{REGENERATE}"
  );
}

// 02.03. an area inside an area of the same level chains through it
#[test]
#[ignore]
fn _02_03_a_neighbourhood_inside_a_neighbourhood_chains_through_it() {
  let conn = world().open_sqlite();
  assert_eq!(
    paths_of(&conn, way(196_616_079)),
    vec![vec![APARECIDA, SANTOS, SAO_PAULO, BRASIL]],
    "{REGENERATE}"
  );
  let paths = paths_of(&conn, way(185_852_085));
  assert_eq!(paths.len(), 1);
  assert_eq!(paths[0].len(), 5);
  assert_eq!(
    paths[0][0],
    way(196_616_079),
    "the innermost neighbourhood comes first"
  );
  assert_eq!(
    friendly_name("rua aureliano coutinho conjunto habitacional jau"),
    "Rua Aureliano Coutinho, Conjunto Habitacional Jaú, Aparecida, Santos, São Paulo, Brasil"
  );
}

// 02.04. the chain is sparse — no neighbourhood around, straight to the city
#[test]
#[ignore]
fn _02_04_a_street_outside_every_neighbourhood_attaches_to_its_city() {
  let conn = world().open_sqlite();
  assert_eq!(
    paths_of(&conn, way(360_562_735)),
    vec![vec![SANTOS, SAO_PAULO, BRASIL]],
    "{REGENERATE}"
  );
}

// 02.05. a neighbourhood from a relation and one from a place way resolve alike
#[test]
#[ignore]
fn _02_05_neighbourhoods_from_relations_and_from_ways_resolve_alike() {
  let conn = world().open_sqlite();
  let under_santos = vec![vec![SANTOS, SAO_PAULO, BRASIL]];
  assert_eq!(
    paths_of(&conn, relation(4_074_000)),
    under_santos,
    "{REGENERATE}"
  );
  assert_eq!(paths_of(&conn, way(1_223_042_714)), under_santos);
}

// 03.00. the ancestry is indexed with the name, and tells homonym streets apart; a street
// that crosses two neighbourhoods answers once under each of them
#[test]
#[ignore]
fn _03_00_the_ancestry_tells_homonym_streets_apart() {
  for (query, neighbourhood, way) in [
    ("rua bento de abreu boqueirao", "Boqueirão", 255_734_641),
    ("rua bento de abreu embare", "Embaré", 255_734_641),
  ] {
    let result = world().run(&[query]);
    let top = first(&result);
    assert_eq!(name_at(top, 10).as_deref(), Some(neighbourhood), "{query}");
    assert_eq!(street_way_of(top), way, "{query}; {REGENERATE}");
  }
}

// 03.01. the post code is indexed as written and digits-only
#[test]
#[ignore]
fn _03_01_a_post_code_finds_its_street_in_both_written_forms() {
  for query in ["11380-500", "11380500"] {
    let result = world().run(&[query]);
    let top = first(&result);
    assert_eq!(
      name_at(top, 12).as_deref(),
      Some("Avenida Monteiro Lobato (sentido sul)"),
      "{query}: {top}"
    );
    assert_eq!(street_way_of(top), 360_940_239, "{query}; {REGENERATE}");
  }
}

// 04.00. a street traced over the line two neighbourhoods share hangs from both
#[test]
#[ignore]
fn _04_00_a_street_along_a_shared_boundary_hangs_from_both_neighbourhoods() {
  let conn = world().open_sqlite();

  assert_eq!(
    paths_of(&conn, way(316_743_190)),
    vec![
      vec![JOSE_MENINO, SANTOS, SAO_PAULO, BRASIL],
      vec![MARAPE, SANTOS, SAO_PAULO, BRASIL]
    ],
    "{REGENERATE}"
  );
}

// 04.01. a street crossing two neighbourhoods answers once per path
#[test]
#[ignore]
fn _04_01_a_street_crossing_two_neighbourhoods_answers_one_match_per_path() {
  let conn = world().open_sqlite();
  assert_eq!(
    paths_of(&conn, way(255_734_641)),
    vec![
      vec![BOQUEIRAO, SANTOS, SAO_PAULO, BRASIL],
      vec![EMBARE, SANTOS, SAO_PAULO, BRASIL]
    ],
    "{REGENERATE}"
  );

  let answers = world().run(&["rua bento de abreu"]);
  let crossing: Vec<&serde_json::Value> = matches(&answers)
    .iter()
    .filter(|m| street_way_of(m) == 255_734_641)
    .collect();
  assert_eq!(crossing.len(), 2, "one match per path");
  let neighbourhoods: Vec<Option<String>> = crossing.iter().map(|m| name_at(m, 10)).collect();
  assert_eq!(
    neighbourhoods,
    vec![Some("Boqueirão".to_string()), Some("Embaré".to_string())]
  );
  assert_ne!(crossing[0]["id"], crossing[1]["id"], "one id per path");
}

// 04.02. the country is the root, and an area lists the areas directly inside it
#[test]
#[ignore]
fn _04_02_the_country_is_the_root_and_an_area_lists_what_is_directly_inside_it() {
  let conn = world().open_sqlite();
  assert_eq!(
    ids_where(
      &conn,
      "SELECT admin_level_id FROM admin_levels_edges WHERE parent_id = 0",
    ),
    vec![BRASIL]
  );

  let neighbourhoods_of_santos = ids_where(
    &conn,
    "SELECT al.id FROM admin_levels al \
     WHERE al.admin_level = 10 \
       AND al.id IN (SELECT admin_level_id FROM admin_levels_edges WHERE parent_id = 596885) \
     ORDER BY al.id",
  );
  for id in [EMBARE, BOQUEIRAO, APARECIDA] {
    assert!(
      neighbourhoods_of_santos.contains(&id),
      "{id} is in Santos; {REGENERATE}"
    );
  }
  assert!(
    !neighbourhoods_of_santos.contains(&way(196_616_079)),
    "the neighbourhood inside Aparecida hangs from it, not from the city"
  );
  assert_eq!(
    parents_of(&conn, way(196_616_079)),
    vec![APARECIDA],
    "one step down from Aparecida"
  );
}

// 04.03. a road leaving its neighbourhood into the next city keeps both branches, the
// neighbourhood and the city it runs into, never the city the neighbourhood is in
#[test]
#[ignore]
fn _04_03_a_road_leaving_its_neighbourhood_into_the_next_city_keeps_both_branches() {
  let conn = world().open_sqlite();
  assert_eq!(
    parents_of(&conn, RANGONI_ROAD),
    vec![GUARUJA, MONTE_CABRAO],
    "{REGENERATE}"
  );
  let paths: Vec<Vec<String>> = paths_of(&conn, RANGONI_ROAD)
    .iter()
    .map(|path| names_of(&conn, path))
    .collect();
  let expected: Vec<Vec<String>> = [
    vec!["Guarujá", "São Paulo", "Brasil"],
    vec!["Monte Cabrão", "Santos", "São Paulo", "Brasil"],
  ]
  .iter()
  .map(|path| path.iter().map(|name| name.to_string()).collect())
  .collect();
  assert_eq!(paths, expected, "{REGENERATE}");
}
