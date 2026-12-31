use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use geo::BoundingRect;
use serde_json::Value;

use crate::admin_level::index_at;
use crate::common::admin_levels_by_location::{FILE, bytes_beside, parse};
use crate::common::harness::{decode_wkb, get, packed_entries, world};
use crate::common::query::matches;
use crate::extract::REGENERATE;
use crate::general::world;

const POINT: &str = "-23.970949,-46.318730";
const POINT_BESIDE_TWO_BLOCKS: &str = "-23.999000,-46.300000";
const TEXT: &str = "rua januario dos santos, santos";
const CELLS_PER_DEGREE: f64 = 20.0;
const MAX_RESULTS: usize = 10;

type bounds = [f64; 4];

const INSIDE_A_CELL: bounds = [-46.325, -46.315, -23.975, -23.965];
const NORTH_OF_THE_BLOCKS: bounds = [-46.40, -46.20, -24.00, -23.94];
const SOUTH_OF_THE_BLOCKS: bounds = [-46.40, -46.20, -24.05, -24.00];
const ACROSS_THE_BLOCKS: bounds = [-46.40, -46.20, -24.05, -23.94];

fn wkt_of([west, east, south, north]: bounds) -> String {
  format!(
    "POLYGON(({west} {south}, {east} {south}, {east} {north}, {west} {north}, {west} {south}))"
  )
}

fn asked_at(w: &world, dir: &Path, query: &str, bounds: bounds) -> Value {
  let out = w.geolite_in(dir, &["query", query, "--bounding-wkt", &wkt_of(bounds)]);
  assert_eq!(out.status, 0, "{}", out.stderr);
  serde_json::from_str(&out.stdout).expect("an answer in json")
}

fn assert_inside(answer: &Value, [west, east, south, north]: bounds) {
  assert!(!matches(answer).is_empty(), "{REGENERATE}");
  for found in matches(answer) {
    let lat = found["latitude"].as_f64().expect("a latitude");
    let lon = found["longitude"].as_f64().expect("a longitude");
    assert!(
      (south..=north).contains(&lat) && (west..=east).contains(&lon),
      "{} is outside the region",
      found["friendly_name"]
    );
  }
}

fn distances(answer: &Value) -> Vec<u64> {
  matches(answer)
    .iter()
    .map(|found| {
      found["coordinates_distance_in_meters"]
        .as_u64()
        .expect("a distance")
    })
    .collect()
}

fn loose_copy(w: &world, name: &str) -> PathBuf {
  let dir = w.world_copy(name);
  assert!(dir.join("br").join(FILE).is_file());
  dir
}

// 00.00. a build leaves every admin level in each cell its bounding box touches, the ones with a
// side of a degree or more apart, inside the packed base
#[test]
#[ignore]
fn _00_00_a_build_packs_every_admin_level_in_the_cells_its_box_touches() {
  let w = world();
  assert!(packed_entries(&w.sqlite_path).contains(&FILE.to_string()));
  let written = parse(&bytes_beside(&w.sqlite_path).expect("the base packs its file"));

  let mut expected: BTreeMap<(u64, u64), Vec<u64>> = BTreeMap::new();
  let mut large: Vec<u64> = Vec::new();
  let conn = w.open_sqlite();
  let mut stmt = conn
    .prepare("SELECT id, wkb FROM admin_levels ORDER BY id")
    .expect("failed to prepare");
  let mut rows = stmt.query([]).expect("failed to query");
  while let Some(row) = rows.next().expect("failed to read an admin level") {
    let id = row.get::<_, i64>(0).expect("an id") as u64;
    let shape = decode_wkb(&row.get::<_, Vec<u8>>(1).expect("a shape"));
    let rect = shape.bounding_rect().expect("a box");
    if rect.width() >= 1.0 || rect.height() >= 1.0 {
      large.push(id);
      continue;
    }
    let step = |degrees: f64| (degrees * CELLS_PER_DEGREE).floor() as u64;
    for row in step(rect.min().y + 90.0)..=step(rect.max().y + 90.0) {
      for column in step(rect.min().x + 180.0)..=step(rect.max().x + 180.0) {
        expected.entry((row, column)).or_default().push(id);
      }
    }
  }

  assert!(!large.is_empty(), "{REGENERATE}");
  assert_eq!(written.large_ids(), large);
  let cells = written.cells();
  assert_eq!(cells.len(), expected.len(), "a cell is written once");
  assert_eq!(cells.into_iter().collect::<BTreeMap<_, _>>(), expected);
  assert!(written.index.block.iter().skip(1).all(|&gap| gap > 0));
  assert_eq!(written.index.length, written.lengths);
}

// 00.01. the stage writes the same bytes on every run
#[test]
#[ignore]
fn _00_01_a_rerun_writes_the_same_bytes() {
  let w = world();
  let dir = loose_copy(w, "located_rerun");
  let sqlite = dir.join("br/data.sqlite3");
  let before = bytes_beside(&sqlite).expect("a file");
  index_at(w, &dir, "coordinates");
  assert!(bytes_beside(&sqlite).expect("a file") == before);
}

// 00.02. a folder and a packed base answer the same, by coordinate and inside a region
#[test]
#[ignore]
fn _00_02_a_folder_and_a_packed_base_answer_the_same() {
  let w = world();
  let dir = loose_copy(w, "located_loose");
  for query in [POINT, TEXT] {
    for bounds in [INSIDE_A_CELL, ACROSS_THE_BLOCKS] {
      let wkt = wkt_of(bounds);
      let packed = w.run(&[query, "--bounding-wkt", &wkt]);
      let loose = asked_at(w, &dir, query, bounds);
      assert_eq!(packed["matches"], loose["matches"], "{query} in {wkt}");
    }
  }
}

// 00.03. a region smaller than a cell answers only what is inside it
#[test]
#[ignore]
fn _00_03_a_region_inside_one_cell_keeps_only_what_is_in_it() {
  let w = world();
  for query in [POINT, "rua"] {
    let answer = w.run(&[query, "--bounding-wkt", &wkt_of(INSIDE_A_CELL)]);
    assert_inside(&answer, INSIDE_A_CELL);
  }
}

// 00.04. a region over two blocks answers the nearest of what its two halves answer
#[test]
#[ignore]
fn _00_04_a_region_across_blocks_answers_what_its_halves_do() {
  let w = world();
  let asked = |bounds| {
    let answer = w.run(&[POINT_BESIDE_TWO_BLOCKS, "--bounding-wkt", &wkt_of(bounds)]);
    assert_inside(&answer, bounds);
    distances(&answer)
  };
  let mut halves = asked(NORTH_OF_THE_BLOCKS);
  halves.extend(asked(SOUTH_OF_THE_BLOCKS));
  halves.sort_unstable();
  halves.truncate(MAX_RESULTS);
  assert_eq!(asked(ACROSS_THE_BLOCKS), halves);
}

// 00.05. a base without the file says it answers no coordinate, and answers none
#[test]
#[ignore]
fn _00_05_a_base_without_the_file_answers_no_coordinate_and_says_so() {
  let w = world();
  let dir = loose_copy(w, "located_absent");
  std::fs::remove_file(dir.join("br").join(FILE)).expect("failed to remove the file");

  let answer = w.geolite_in(&dir, &["query", POINT]);
  assert_eq!(answer.status, 0, "{}", answer.stderr);
  let answer: Value = serde_json::from_str(&answer.stdout).expect("an answer in json");
  assert_eq!(answer["databases"][0]["coordinates_to_address"], false);
  assert!(matches(&answer).is_empty());
  assert!(matches(&asked_at(w, &dir, TEXT, ACROSS_THE_BLOCKS)).is_empty());

  let s = w.start_server_at(&dir);
  let status = get(s.port, "/status");
  assert_eq!(status.status, 503);
  assert_eq!(status.json()["databases"][0]["text_to_address"], true);
  assert_eq!(
    status.json()["databases"][0]["coordinates_to_address"],
    false
  );
}
