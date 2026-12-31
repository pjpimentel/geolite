use std::path::{Path, PathBuf};

use crate::admin_level::index_at;
use crate::common::harness::{encode, get, packed_entry, plain, query_at, world};
use crate::common::house_numbers::{FILE, PRECISION, parse, written};
use crate::common::message::record_kind;
use crate::common::query::first;
use crate::extract::{REGENERATE, count, extracted, scratch, stage};
use crate::general::world;
use crate::house_number::{
  FIRST_INJECTED_NODE, HOUSE_NUMBERS, house_numbers_at, indexed, injected, injected_numbers, linked,
};
use serde_json::Value;

const ADMIN_LEVELS_PER_BLOCK: usize = 32;
const TEXT_QUERY: &str = "rua januario dos santos, santos 197";

type number_row = (u64, i64, String, Vec<u8>);

fn file_of(s: &scratch) -> PathBuf {
  s.dir.join("br").join(FILE)
}

fn bytes_of(s: &scratch) -> Vec<u8> {
  std::fs::read(file_of(s)).expect("the base has a file of house numbers")
}

fn optimized_at(w: &world, dir: &Path) -> String {
  plain(&stage(w, dir, &["exec", "optimize-house-numbers"]).stdout)
}

fn numbers_of(s: &scratch) -> Vec<number_row> {
  s.ledger()
    .prepare(
      "SELECT node_id, admin_level_id, number, wkb FROM house_numbers \
       ORDER BY admin_level_id, node_id",
    )
    .expect("failed to prepare")
    .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
    .expect("failed to query")
    .map(|r| r.expect("failed to read a house number"))
    .collect()
}

fn blocks_of(written: &written) -> Vec<Vec<u64>> {
  written
    .records
    .iter()
    .map(|record| {
      let record_kind::numbers(block) = record else {
        panic!("an optimized file holds numbers alone: {record:?}");
      };
      block
        .admin_level_id
        .iter()
        .scan(0, |last, difference| {
          *last += difference;
          Some(*last)
        })
        .collect()
    })
    .collect()
}

// 00.00. a build leaves the numbers optimized inside the packed base: whole blocks in the order of
// their admin levels, found by the index, at the precision of the preset
#[test]
#[ignore]
fn _00_00_a_build_packs_the_house_numbers_in_ordered_blocks_with_an_index() {
  let w = world();
  let bytes = packed_entry(&w.sqlite_path, FILE).expect("the base packs its house numbers");
  let written = parse(&bytes);
  assert_eq!(written.precision, PRECISION);

  let blocks = blocks_of(&written);
  assert!(blocks.len() > 1, "{REGENERATE}");
  let (last, whole) = blocks.split_last().expect("a block");
  assert!(whole.iter().all(|ids| ids.len() == ADMIN_LEVELS_PER_BLOCK));
  assert!((1..=ADMIN_LEVELS_PER_BLOCK).contains(&last.len()));
  let ids: Vec<u64> = blocks.concat();
  assert!(
    ids.is_sorted_by(|a, b| a < b),
    "an admin level is in one block alone, and the blocks follow the ids"
  );

  let index = written.index.expect("an optimized file has an index");
  let firsts: Vec<u64> = index
    .first_admin_level_id
    .iter()
    .scan(0, |last, difference| {
      *last += difference;
      Some(*last)
    })
    .collect();
  let expected: Vec<u64> = blocks.iter().map(|ids| ids[0]).collect();
  assert_eq!(firsts, expected);
  assert_eq!(index.length.len(), blocks.len());

  assert_eq!(
    count(&w.open_sqlite(), "SELECT COUNT(*) FROM house_numbers"),
    HOUSE_NUMBERS
  );
}

fn answers_at(w: &world, dir: &Path, points: &[(f64, f64)]) -> Vec<Value> {
  let s = w.start_server_at(dir);
  points
    .iter()
    .map(|(lat, lon)| {
      let asked = encode(&format!("{lat},{lon}"));
      get(s.port, &format!("/geocode?query={asked}")).json()
    })
    .collect()
}

// 00.01. optimizing changes no number and no answer, on every numbered street, and a second run
// writes the same bytes
#[test]
#[ignore]
fn _00_01_optimizing_changes_no_number_and_no_answer() {
  let w = world();
  let s = indexed(w, "house_numbers_optimized");
  index_at(w, &s.dir, "coordinates");
  let numbers = numbers_of(&s);
  let points: Vec<(f64, f64)> = numbers
    .chunk_by(|a, b| a.1 == b.1)
    .map(|of_street| {
      let geo::Geometry::Point(point) = crate::common::harness::decode_wkb(&of_street[0].3) else {
        panic!("a house number is a point");
      };
      (point.y(), point.x())
    })
    .collect();
  assert!(points.len() > ADMIN_LEVELS_PER_BLOCK, "{REGENERATE}");
  assert!(parse(&bytes_of(&s)).index.is_none());
  let before = answers_at(w, &s.dir, &points);
  let stored = before
    .iter()
    .filter(|answer| first(answer)["house_number"]["kind"] == "from_osm_data")
    .count();
  assert!(
    stored > ADMIN_LEVELS_PER_BLOCK,
    "the points read stored numbers of more than one block, but for the corners another street is \
     nearer to: {stored} of {}",
    points.len()
  );

  assert!(optimized_at(w, &s.dir).contains("optimized house numbers in"));

  let optimized = bytes_of(&s);
  assert!(parse(&optimized).index.is_some());
  assert_eq!(numbers_of(&s), numbers);
  assert_eq!(answers_at(w, &s.dir, &points), before);

  optimized_at(w, &s.dir);
  assert_eq!(bytes_of(&s), optimized, "a second run writes the same file");
}

// 00.02. a number written after the optimization is appended to the blocks already there
#[test]
#[ignore]
fn _00_02_a_number_extracted_after_the_optimization_joins_the_ones_written() {
  const LATER: [&str; 1] = ["100"];

  let w = world();
  let (s, _) = linked(w, "house_numbers_reopened");
  let before = numbers_of(&s);
  optimized_at(w, &s.dir);
  let blocks = parse(&bytes_of(&s)).records.len();

  crate::house_number::inject(&s, &LATER);
  let out = house_numbers_at(w, &s.dir, &[]);

  assert!(
    plain(&out.stdout).contains("extracted 1 house numbers in"),
    "{}",
    out.stdout
  );
  let written = parse(&bytes_of(&s));
  assert!(written.index.is_none(), "the file is under construction");
  assert_eq!(written.records.len(), blocks + 1);
  assert_eq!(
    injected_numbers(&s.ledger(), LATER.len()),
    vec![(FIRST_INJECTED_NODE, LATER[0].to_string())]
  );
  let mut after = numbers_of(&s);
  after.retain(|(node, ..)| *node != FIRST_INJECTED_NODE as u64);
  assert_eq!(after, before);
}

// 00.03. a write cut short leaves half a record at the end: it is not read, and the next write
// takes its place
#[test]
#[ignore]
fn _00_03_half_a_record_at_the_end_is_ignored_and_written_over() {
  let w = world();
  let s = indexed(w, "house_numbers_cut_short");
  let whole = bytes_of(&s);
  let numbers = numbers_of(&s);
  let answer = query_at(w, &s.dir, TEXT_QUERY);

  let mut cut = whole.clone();
  let header = usize::from(whole[0]) + 1;
  cut.extend_from_slice(&whole[header..whole.len() / 2]);
  std::fs::write(file_of(&s), &cut).expect("failed to write half a record");
  assert_eq!(query_at(w, &s.dir, TEXT_QUERY), answer);

  crate::house_number::inject(&s, &["100"]);
  house_numbers_at(w, &s.dir, &[]);
  let written = bytes_of(&s);
  assert!(written.starts_with(&whole));
  assert_eq!(parse(&written).records.len(), 2);
  assert_eq!(numbers_of(&s).len(), numbers.len() + 1);
}

// 00.04. a number is written as a value only when its digits read back the same; any other keeps
// its text
#[test]
#[ignore]
fn _00_04_every_number_reads_back_as_it_was_written() {
  const NUMBERS: [&str; 10] = [
    "0",
    "007",
    "12A",
    "82-52",
    "999999999",
    "1234567890",
    "99999999999999999999",
    "Lote 5",
    "Nº 5 é ção",
    "５",
  ];

  let w = world();
  let (s, _) = injected(w, "house_numbers_as_written", &NUMBERS);
  let expected: Vec<(i64, String)> = NUMBERS
    .iter()
    .enumerate()
    .map(|(offset, number)| (FIRST_INJECTED_NODE + offset as i64, number.to_string()))
    .collect();
  assert_eq!(injected_numbers(&s.ledger(), NUMBERS.len()), expected);
  optimized_at(w, &s.dir);
  assert_eq!(injected_numbers(&s.ledger(), NUMBERS.len()), expected);
}

// 00.05. a base without a number has no file, and there is nothing to optimize
#[test]
#[ignore]
fn _00_05_a_base_without_numbers_has_nothing_to_optimize() {
  let w = world();
  let s = extracted(
    w,
    "house_numbers_none",
    "2",
    &["--tags-ignore-list", "addr:housenumber"],
  );
  crate::admin_level::admin_levels_at(w, &s.dir, "2,4,8,10,12", &[]);
  house_numbers_at(w, &s.dir, &[]);
  for index in ["admin-levels-hierarchy", "addresses"] {
    index_at(w, &s.dir, index);
  }
  assert!(!file_of(&s).exists());
  assert!(optimized_at(w, &s.dir).contains("skipping optimize-house-numbers"));
  let answer = query_at(w, &s.dir, TEXT_QUERY);
  assert_eq!(
    first(&answer)["house_number"]["kind"],
    "presumed_from_constants"
  );
}

// 00.06. a stage that asks for the house numbers finds them inside a base already packed, and leaves
// it as it is
#[test]
#[ignore]
fn _00_06_the_house_numbers_of_a_packed_base_are_found_by_the_stage_that_requires_them() {
  let w = world();
  let s = extracted(w, "house_numbers_of_a_packed_base", "2", &[]);
  let packed = s.dir.join("br.geolite");
  std::fs::copy(&w.sqlite_path, &packed).expect("failed to copy the packed base");
  let before = std::fs::read(&packed).expect("failed to read the packed base");

  stage(w, &s.dir, &["exec", "optimize-delete-intermediary-data"]);

  assert!(!s.dir.join("osm_data.sqlite3").exists());
  assert!(std::fs::read(&packed).expect("the base stays") == before);
}
