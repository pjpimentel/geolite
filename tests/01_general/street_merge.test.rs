use std::collections::HashMap;
use std::path::Path;

use crate::admin_level::{admin_levels_at, index_at, indexed};
use crate::common::admin_levels_by_location::located_count;
use crate::common::harness::{decode_wkb, merged_way_ids_of, output, plain, query_at, world};
use crate::common::query::{level_at, matches, name_at, point_of};
use crate::extract::{REGENERATE, count, extracted, scratch, stage};
use crate::general::world;
use crate::isolated_admin_levels::isolated_deleted_at;
use geo::{Contains, Geometry, LineString, Point};

pub(crate) const LOWER_WAY: u64 = 255_710_390;
pub(crate) const UPPER_WAY: u64 = 729_205_713;
pub(crate) const APART_WAYS: [u64; 2] = [169_924_327, 489_092_642];
const EUCLIDES_CROSSING: u64 = 38_791_238;
const EUCLIDES_WAYS: [u64; 5] = [
  EUCLIDES_CROSSING,
  483_127_426,
  483_127_429,
  858_402_097,
  858_402_098,
];
const EUCLIDES_ACROSS_THE_GAP: u64 = 482_330_396;
const CROSSED_WAY: u64 = 48_489_554;
const CROSSING_WAY: u64 = 367_258_160;
const NAME_OF_THE_CROSSED_WAY: &str = "Eduardo Ferreira";
const PRACA_DA_PAZ: u64 = 92_741_038;
const RUA: u8 = 0;
const AVENIDA: u8 = 1;
pub(crate) const SAO_PAULO: i64 = 596_409;
pub(crate) const GUARUJA: i64 = 596_927;
pub(crate) const EMBARE: i64 = 8_565_765;
const GONZAGA: i64 = 8_565_769;
pub(crate) const JOSE_MENINO: i64 = 8_565_771;
pub(crate) const STREETS: i64 = 11_463;
const STREETS_AFTER: i64 = 6_761;
const PIECES: i64 = 2_030;
pub(crate) const NUMBERS_MOVED: usize = 245;
pub(crate) const TEXT_QUERY: &str = "rua castro alves, embare, santos, sao paulo";
pub(crate) const EUCLIDES_GONZAGA_QUERY: &str = "rua euclides da cunha, gonzaga, santos, sao paulo";
const EUCLIDES_JOSE_MENINO_QUERY: &str = "rua euclides da cunha, jose menino, santos, sao paulo";

pub(crate) fn way(osm_id: u64) -> i64 {
  (osm_id << 1) as i64
}

pub(crate) fn writable(dir: &Path) -> rusqlite::Connection {
  rusqlite::Connection::open(dir.join("br/data.sqlite3"))
    .expect("failed to open the scratch database for writing")
}

fn rows_of(conn: &rusqlite::Connection, ways: &[u64]) -> i64 {
  let ids: Vec<String> = ways.iter().map(|&osm_id| way(osm_id).to_string()).collect();
  count(
    conn,
    &format!(
      "SELECT COUNT(*) FROM admin_levels WHERE id IN ({})",
      ids.join(", ")
    ),
  )
}

fn street_rows(conn: &rusqlite::Connection) -> i64 {
  count(
    conn,
    "SELECT COUNT(*) FROM admin_levels WHERE admin_level = 12",
  )
}

fn traced_rows(conn: &rusqlite::Connection) -> i64 {
  count(
    conn,
    "SELECT COUNT(*) FROM admin_levels WHERE merged_way_ids IS NOT NULL",
  )
}

pub(crate) fn assert_refused(out: &output, reason: &str) {
  assert_eq!(out.status, 1, "stderr: {}", out.stderr);
  assert!(plain(&out.stderr).contains(reason), "{}", out.stderr);
}

// the merge stage run where it is expected to refuse, so the exit code is the scenario's to assert
fn merge_refused(w: &world, dir: &Path) -> output {
  w.geolite_in(dir, &["exec", "optimize-merge-admin-levels"])
}

fn summary_of(streets_after: i64, pieces: i64) -> String {
  format!(
    "merged {} street ways into {pieces} streets in",
    STREETS - streets_after + pieces
  )
}

pub(crate) fn merged_summary() -> String {
  summary_of(STREETS_AFTER, PIECES)
}

pub(crate) fn merged_at(w: &world, dir: &Path) -> output {
  stage(w, dir, &["exec", "optimize-merge-admin-levels"])
}

pub(crate) fn indexed_and_merged(w: &world, dir: &Path) {
  index_at(w, dir, "admin-levels-hierarchy");
  isolated_deleted_at(w, dir);
  merged_at(w, dir);
  index_at(w, dir, "addresses");
  index_at(w, dir, "coordinates");
}

// the streets and the house numbers of a scratch, the hierarchy resolved and nothing merged yet
pub(crate) fn resolved(w: &world, name: &str) -> scratch {
  let s = extracted(w, name, "2", &[]);
  admin_levels_at(w, &s.dir, "2,4,8,10,12", &[]);
  stage(w, &s.dir, &["exec", "extract-osm-house-numbers"]);
  index_at(w, &s.dir, "admin-levels-hierarchy");
  s
}

pub(crate) fn geometry_of(conn: &rusqlite::Connection, id: i64) -> Geometry<f64> {
  let wkb: Vec<u8> = conn
    .query_row("SELECT wkb FROM admin_levels WHERE id = ?1", [id], |r| {
      r.get(0)
    })
    .unwrap_or_else(|e| panic!("no admin_levels row {id}: {e}"));
  decode_wkb(&wkb)
}

pub(crate) fn lines_of(conn: &rusqlite::Connection, id: i64) -> Vec<LineString<f64>> {
  match geometry_of(conn, id) {
    Geometry::LineString(line) => vec![line],
    Geometry::MultiLineString(lines) => lines.0,
    other => panic!("street {id} is not a line: {other:?}"),
  }
}

pub(crate) fn parents_of(conn: &rusqlite::Connection, id: i64) -> Vec<i64> {
  conn
    .prepare(
      "SELECT parent_id FROM admin_levels_edges \
       WHERE admin_level_id = ?1 AND parent_id <> 0 ORDER BY parent_id",
    )
    .expect("failed to prepare")
    .query_map([id], |r| r.get(0))
    .expect("failed to query")
    .map(|r| r.expect("failed to read a parent id"))
    .collect()
}

fn street_of_each_number(conn: &rusqlite::Connection) -> Vec<(i64, i64)> {
  conn
    .prepare("SELECT node_id, admin_level_id FROM house_numbers ORDER BY node_id")
    .expect("failed to prepare")
    .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
    .expect("failed to query")
    .map(|r| r.expect("failed to read a house number"))
    .collect()
}

// what the merge may change, as three strings: the rows, their edges and the street of each number
pub(crate) fn snapshot(conn: &rusqlite::Connection) -> (String, String, String) {
  let read = |sql: &str| -> String {
    conn
      .query_row(sql, [], |r| r.get::<_, Option<String>>(0))
      .expect("failed to read the snapshot")
      .unwrap_or_default()
  };
  (
    read(
      "SELECT GROUP_CONCAT(id || ':' || LENGTH(wkb) || ':' || COALESCE(HEX(merged_way_ids), '')) FROM \
       (SELECT id, wkb, merged_way_ids FROM admin_levels ORDER BY id)",
    ),
    read(
      "SELECT GROUP_CONCAT(admin_level_id || '>' || COALESCE(NULLIF(parent_id, 0), '')) FROM \
       (SELECT admin_level_id, parent_id FROM admin_levels_edges ORDER BY admin_level_id, parent_id)",
    ),
    read(
      "SELECT GROUP_CONCAT(node_id || ':' || admin_level_id) FROM \
       (SELECT node_id, admin_level_id FROM house_numbers ORDER BY node_id)",
    ),
  )
}

fn located(s: &scratch) -> i64 {
  located_count(&s.dir.join("br/data.sqlite3"))
}

fn indexed_after(w: &world, s: &scratch) {
  index_at(w, &s.dir, "addresses");
  index_at(w, &s.dir, "coordinates");
}

pub(crate) fn assert_the_tables_are_consistent(conn: &rusqlite::Connection) {
  assert_eq!(
    count(conn, "SELECT COUNT(*) FROM admin_levels"),
    count(
      conn,
      "SELECT COUNT(DISTINCT admin_level_id) FROM admin_levels_edges"
    ),
    "every area keeps one hierarchy row at least, and no area that is gone keeps one"
  );
  for (table, column) in [
    ("admin_levels_edges", "admin_level_id"),
    ("admin_levels_edges", "parent_id"),
    ("house_numbers", "admin_level_id"),
  ] {
    assert_eq!(
      count(
        conn,
        &format!(
          "SELECT COUNT(*) FROM {table} \
           WHERE {column} <> 0 AND {column} NOT IN (SELECT id FROM admin_levels)"
        )
      ),
      0,
      "{table}.{column} points at a row that is gone"
    );
  }
}

pub(crate) fn assert_a_run_with_nothing_to_do_keeps_the_indexes(
  w: &world,
  s: &scratch,
  run: fn(&world, &Path) -> output,
  skipped: &str,
) {
  indexed_after(w, s);
  let before_the_run = located(s);
  let before = snapshot(&s.ledger());

  let again = plain(&run(w, &s.dir).stdout);

  assert!(again.contains(skipped), "{again}");
  assert_eq!(snapshot(&s.ledger()), before);
  assert!(s.dir.join("br/index.tantivy").is_dir());
  assert_eq!(located(s), before_the_run);
}

pub(crate) fn assert_the_indexes_are_cleared_and_recreated(
  w: &world,
  s: &scratch,
  run: fn(&world, &Path) -> output,
  query: &str,
) {
  indexed_after(w, s);
  assert!(s.dir.join("br/index.tantivy").is_dir());

  let out = run(w, &s.dir);

  assert!(
    plain(&out.stdout).contains(
      "next run `geolite exec index-addresses br` and `geolite exec index-coordinates br`"
    ),
    "{}",
    out.stdout
  );
  assert!(!s.dir.join("br/index.tantivy").exists());
  assert_eq!(located(s), 0);
  let asked = w.geolite_in(&s.dir, &["query", query]);
  assert_eq!(asked.status, 1);
  assert!(
    asked.stderr.contains("tantivy index not found"),
    "{}",
    asked.stderr
  );

  indexed_after(w, s);
}

// what the ledger says a source brought: the admin levels and the house numbers it counted
pub(crate) fn ledger_counts(conn: &rusqlite::Connection) -> (i64, i64) {
  conn
    .query_row(
      "SELECT admin_levels_count, house_numbers_count FROM osm_pbf_files",
      [],
      |r| Ok((r.get(0)?, r.get(1)?)),
    )
    .expect("failed to read the ledger")
}

pub(crate) fn assert_the_ledger_counts_the_extraction(conn: &rusqlite::Connection) {
  let (admins, houses) = ledger_counts(conn);
  assert_eq!(
    admins,
    count(
      conn,
      "SELECT COUNT(*) FROM admin_levels WHERE wkb IS NOT NULL"
    )
  );
  assert_eq!(houses, count(conn, "SELECT COUNT(*) FROM house_numbers"));
}

pub(crate) fn set_column(dir: &Path, osm_id: u64, column: &str, value: impl rusqlite::ToSql) {
  let changed = writable(dir)
    .execute(
      &format!("UPDATE admin_levels SET {column} = ?2 WHERE id = ?1"),
      rusqlite::params![way(osm_id), value],
    )
    .unwrap_or_else(|e| panic!("failed to write {column}: {e}"));
  assert_eq!(changed, 1, "{REGENERATE}");
}

fn column_of<T: rusqlite::types::FromSql>(
  conn: &rusqlite::Connection,
  osm_id: u64,
  column: &str,
) -> Option<T> {
  conn
    .query_row(
      &format!("SELECT {column} FROM admin_levels WHERE id = ?1"),
      [way(osm_id)],
      |r| r.get(0),
    )
    .unwrap_or_else(|e| panic!("failed to read {column}: {e}"))
}

fn set_post_codes(dir: &Path, codes: [(u64, Option<&str>); 2]) {
  for (osm_id, code) in codes {
    set_column(dir, osm_id, "post_code", code);
  }
}

// the lower way of the street is driven both ways and the upper one only one way, which keeps a row
// for each: the scenarios of one street folded out of the two drive both the same way
fn drive_both_ways(dir: &Path, ways: [u64; 2]) {
  for osm_id in ways {
    set_column(dir, osm_id, "two_way", true);
  }
}

pub(crate) fn set_street_kind(dir: &Path, osm_id: u64, kind: Option<u8>) {
  set_column(dir, osm_id, "street_kind", kind);
}

fn street_kind_of(conn: &rusqlite::Connection, osm_id: u64) -> Option<u8> {
  column_of(conn, osm_id, "street_kind")
}

// 00.00. ways that touch fold into the one with the smallest id, keeping the lines of both
#[test]
#[ignore]
fn _00_00_ways_that_touch_fold_into_the_smallest_id() {
  let w = world();
  let s = resolved(w, "street_merge_fold");
  let (lower, upper) = {
    let conn = s.ledger();
    (
      lines_of(&conn, way(LOWER_WAY)),
      lines_of(&conn, way(UPPER_WAY)),
    )
  };

  let stdout = plain(&merged_at(w, &s.dir).stdout);
  assert!(
    stdout.contains(&summary_of(STREETS_AFTER, PIECES)),
    "{REGENERATE}:\n{stdout}"
  );

  let conn = s.ledger();
  assert_eq!(
    count(
      &conn,
      &format!(
        "SELECT COUNT(*) FROM admin_levels WHERE id = {}",
        way(UPPER_WAY)
      )
    ),
    0,
    "the way with the larger id is absorbed"
  );
  assert_eq!(
    lines_of(&conn, way(LOWER_WAY)),
    [lower, upper].concat(),
    "the street keeps the lines of both ways, the smallest id first"
  );
  assert_eq!(
    merged_way_ids_of(&conn, way(LOWER_WAY)),
    Some(vec![LOWER_WAY, UPPER_WAY]),
    "each line is named by the way it came from, in the order of the lines"
  );
  assert_eq!(
    count(
      &conn,
      "SELECT COUNT(*) FROM admin_levels WHERE admin_level = 12"
    ),
    STREETS_AFTER,
    "{REGENERATE}"
  );
  assert_eq!(
    count(
      &conn,
      "SELECT COUNT(*) FROM admin_levels WHERE merged_way_ids IS NOT NULL"
    ),
    PIECES,
    "every folded street is traced, and nothing else is"
  );
  let traced: Vec<i64> = conn
    .prepare("SELECT id FROM admin_levels WHERE merged_way_ids IS NOT NULL")
    .expect("failed to prepare the traced streets")
    .query_map([], |r| r.get(0))
    .expect("failed to query the traced streets")
    .map(|r| r.expect("failed to read a traced street"))
    .collect();
  assert!(
    traced
      .iter()
      .all(|&id| merged_way_ids_of(&conn, id).is_some_and(|ways| ways.len() >= 2)),
    "the trace names two ways at least"
  );
}

// 00.01. ways farther apart than the reach stay apart, under the same name and the same chain
#[test]
#[ignore]
fn _00_01_ways_farther_apart_than_the_reach_stay_apart() {
  let w = world();
  let s = resolved(w, "street_merge_apart");
  let before: Vec<Vec<LineString<f64>>> = APART_WAYS
    .iter()
    .map(|&osm_id| lines_of(&s.ledger(), way(osm_id)))
    .collect();

  merged_at(w, &s.dir);

  let conn = s.ledger();
  for (osm_id, lines) in APART_WAYS.into_iter().zip(before) {
    assert_eq!(
      lines_of(&conn, way(osm_id)),
      lines,
      "way {osm_id} keeps its row; {REGENERATE}"
    );
    assert_eq!(
      merged_way_ids_of(&conn, way(osm_id)),
      None,
      "a street that was never folded is not traced"
    );
  }
}

// 00.02. the same name under another chain stays apart
#[test]
#[ignore]
fn _00_02_the_same_name_under_another_chain_stays_apart() {
  let w = world();
  let s = resolved(w, "street_merge_chains");
  merged_at(w, &s.dir);

  let per_parent: Vec<(i64, i64)> = s
    .ledger()
    .prepare(
      "SELECT h.parent_id, COUNT(*) FROM admin_levels_edges h \
       JOIN admin_levels a ON a.id = h.admin_level_id \
       WHERE a.name = 'Castro Alves' AND a.street_kind = 0 GROUP BY h.parent_id ORDER BY h.parent_id",
    )
    .expect("failed to prepare")
    .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
    .expect("failed to query")
    .map(|r| r.expect("failed to read a count"))
    .collect();
  assert_eq!(
    per_parent,
    vec![(SAO_PAULO, 2), (GUARUJA, 1), (EMBARE, 1)],
    "{REGENERATE}"
  );
}

// 00.03. the chain of a folded street is the chain its ways had, and the tables stay consistent
#[test]
#[ignore]
fn _00_03_a_folded_street_keeps_the_chain_of_its_ways() {
  let w = world();
  let s = resolved(w, "street_merge_chain_kept");
  let (lower, upper) = {
    let conn = s.ledger();
    (
      parents_of(&conn, way(LOWER_WAY)),
      parents_of(&conn, way(UPPER_WAY)),
    )
  };
  assert_eq!(lower, upper, "the two ways share their chain; {REGENERATE}");

  merged_at(w, &s.dir);

  let conn = s.ledger();
  assert_eq!(parents_of(&conn, way(LOWER_WAY)), lower);
  assert_the_tables_are_consistent(&conn);
}

// 00.04. the numbers of an absorbed way move to the street it was folded into
#[test]
#[ignore]
fn _00_04_house_numbers_follow_the_street_they_were_folded_into() {
  let w = world();
  let s = resolved(w, "street_merge_numbers");
  let (before, names): (Vec<(i64, i64)>, HashMap<i64, String>) = {
    let conn = s.ledger();
    let names = conn
      .prepare("SELECT id, name FROM admin_levels WHERE admin_level = 12")
      .expect("failed to prepare")
      .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
      .expect("failed to query")
      .map(|r| r.expect("failed to read a name"))
      .collect();
    (street_of_each_number(&conn), names)
  };

  merged_at(w, &s.dir);

  let conn = s.ledger();
  let after = street_of_each_number(&conn);
  assert_eq!(after.len(), before.len(), "no number is lost");
  let moved: Vec<(i64, i64)> = before
    .iter()
    .zip(&after)
    .filter(|(old, new)| old.1 != new.1)
    .map(|(old, new)| (old.1, new.1))
    .collect();
  assert_eq!(moved.len(), NUMBERS_MOVED, "{REGENERATE}");
  for (from, to) in moved {
    assert_eq!(
      names[&from], names[&to],
      "a number stays on a street of its name"
    );
  }
  assert_eq!(
    count(
      &conn,
      &format!(
        "SELECT COUNT(*) FROM house_numbers WHERE number = '35' AND admin_level_id = {}",
        way(LOWER_WAY)
      )
    ),
    1,
    "number 35 moves to the street its way was folded into"
  );
}

// 00.05. a second run finds nothing to fold and leaves the indexes as they are
#[test]
#[ignore]
fn _00_05_a_second_run_changes_nothing_and_keeps_the_indexes() {
  let w = world();
  let s = resolved(w, "street_merge_twice");
  merged_at(w, &s.dir);

  assert_a_run_with_nothing_to_do_keeps_the_indexes(
    w,
    &s,
    merged_at,
    "skipping merge-admin-levels — no street to merge",
  );
}

// 00.06. what it folds makes the two indexes after it stale: it clears them and says so
#[test]
#[ignore]
fn _00_06_the_indexes_after_it_are_cleared_and_have_to_be_recreated() {
  let w = world();
  let s = resolved(w, "street_merge_clears");

  assert_the_indexes_are_cleared_and_recreated(w, &s, merged_at, EUCLIDES_GONZAGA_QUERY);

  let result = query_at(w, &s.dir, EUCLIDES_GONZAGA_QUERY);
  assert_eq!(matches(&result).len(), 1, "the street answers once");
}

// 00.07. the ledger counts what the source brought, and the fold, which only rearranges it,
// leaves the count where the extraction stamped it
#[test]
#[ignore]
fn _00_07_the_ledger_keeps_what_the_source_brought_through_the_merge() {
  let w = world();
  let s = resolved(w, "street_merge_ledger");
  assert_the_ledger_counts_the_extraction(&s.ledger());
  let before = ledger_counts(&s.ledger());

  merged_at(w, &s.dir);

  assert_eq!(ledger_counts(&s.ledger()), before);
  assert!(
    street_rows(&s.ledger()) < before.0,
    "the fold shrank the table, not the ledger"
  );
}

// 00.08. resolving the hierarchy again over the folded rows writes the same edges
#[test]
#[ignore]
fn _00_08_resolving_the_hierarchy_again_keeps_the_edges_of_the_folded_streets() {
  let w = world();
  let s = resolved(w, "street_merge_rehierarchy");
  merged_at(w, &s.dir);
  let before = snapshot(&s.ledger());

  index_at(w, &s.dir, "admin-levels-hierarchy");

  assert_eq!(snapshot(&s.ledger()), before);
  let again = plain(&merged_at(w, &s.dir).stdout);
  assert!(again.contains("skipping merge-admin-levels"), "{again}");
}

// 00.09. a way extracted again after the fold comes back as a row, and the next run absorbs it again
#[test]
#[ignore]
fn _00_09_a_way_extracted_again_is_absorbed_again() {
  let w = world();
  let s = resolved(w, "street_merge_reextracted");
  merged_at(w, &s.dir);
  let before = snapshot(&s.ledger());
  let lines_before = lines_of(&s.ledger(), way(LOWER_WAY));

  admin_levels_at(w, &s.dir, "12", &[]);
  assert_eq!(
    count(
      &s.ledger(),
      "SELECT COUNT(*) FROM admin_levels WHERE admin_level = 12"
    ),
    STREETS,
    "every absorbed way is a row again"
  );

  index_at(w, &s.dir, "admin-levels-hierarchy");
  merged_at(w, &s.dir);

  assert_eq!(snapshot(&s.ledger()), before);
  assert_eq!(
    lines_of(&s.ledger(), way(LOWER_WAY)),
    lines_before,
    "a way the street already holds is not folded into it again"
  );
}

// 00.10. ways that share a neighbourhood fold into one street that belongs to every neighbourhood
// its ways were in, so each label answers once
#[test]
#[ignore]
fn _00_10_ways_that_share_a_neighbourhood_fold_into_a_street_that_belongs_to_all_of_them() {
  let w = world();
  let s = resolved(w, "street_merge_labels");
  assert_eq!(
    parents_of(&s.ledger(), way(EUCLIDES_CROSSING)),
    vec![GONZAGA],
    "the way that carries the street in Gonzaga has only that parent; {REGENERATE}"
  );

  indexed_and_merged(w, &s.dir);

  assert_eq!(
    parents_of(&s.ledger(), way(EUCLIDES_CROSSING)),
    vec![GONZAGA, JOSE_MENINO],
    "the street belongs to every neighbourhood its ways were in"
  );
  let result = query_at(w, &s.dir, EUCLIDES_GONZAGA_QUERY);
  let in_gonzaga = matches(&result)
    .iter()
    .filter(|m| name_at(m, 12).as_deref() == Some("Rua Euclides da Cunha"))
    .filter(|m| name_at(m, 10).as_deref() == Some("Gonzaga"))
    .count();
  assert_eq!(in_gonzaga, 1, "the label answers once");
}

// 00.11. a gap wider than the reach keeps two pieces: the two ends of the street across an avenue
// with a median are 48 m apart
#[test]
#[ignore]
fn _00_11_a_gap_wider_than_the_reach_keeps_two_pieces() {
  let w = world();
  let s = resolved(w, "street_merge_gap");

  merged_at(w, &s.dir);

  let conn = s.ledger();
  assert_eq!(
    count(
      &conn,
      "SELECT COUNT(*) FROM admin_levels WHERE name = 'Euclides da Cunha' AND street_kind = 0"
    ),
    2,
    "{REGENERATE}"
  );
  for osm_id in [EUCLIDES_CROSSING, EUCLIDES_ACROSS_THE_GAP] {
    assert_eq!(
      count(
        &conn,
        &format!(
          "SELECT COUNT(*) FROM admin_levels WHERE id = {}",
          way(osm_id)
        )
      ),
      1,
      "way {osm_id} survives as the street of its piece"
    );
  }
}

// 00.12. each label of a street across two neighbourhoods answers a point inside its own
#[test]
#[ignore]
fn _00_12_each_label_of_a_street_answers_a_point_inside_its_own_neighbourhood() {
  let w = world();
  let s = resolved(w, "street_merge_label_points");
  indexed_and_merged(w, &s.dir);
  let conn = s.ledger();

  for (query, neighbourhood) in [
    (EUCLIDES_GONZAGA_QUERY, GONZAGA),
    (EUCLIDES_JOSE_MENINO_QUERY, JOSE_MENINO),
  ] {
    let result = query_at(w, &s.dir, query);
    let across = matches(&result)
      .iter()
      .find(|m| {
        level_at(m, 12).and_then(|street| street["osm_way_id"].as_u64()) == Some(EUCLIDES_CROSSING)
      })
      .unwrap_or_else(|| panic!("the street that crosses both answers {query:?}"));
    let (latitude, longitude) = point_of(across);
    let blob: Vec<u8> = conn
      .query_row(
        "SELECT wkb FROM admin_levels WHERE id = ?1",
        [neighbourhood],
        |r| r.get(0),
      )
      .expect("failed to read the neighbourhood");
    assert!(
      decode_wkb(&blob).contains(&Point::new(longitude, latitude)),
      "{query:?} answers outside its neighbourhood"
    );
  }
}

// 00.13. a street of many ways keeps the line of every way, its own first and the others in id
// order, and its trace names them in that order
#[test]
#[ignore]
fn _00_13_a_street_of_many_ways_keeps_every_line_in_the_order_of_its_trace() {
  let w = world();
  let s = resolved(w, "street_merge_many_ways");
  let before: Vec<LineString<f64>> = {
    let conn = s.ledger();
    EUCLIDES_WAYS
      .iter()
      .flat_map(|&osm_id| lines_of(&conn, way(osm_id)))
      .collect()
  };

  merged_at(w, &s.dir);

  let conn = s.ledger();
  assert_eq!(
    merged_way_ids_of(&conn, way(EUCLIDES_CROSSING)),
    Some(EUCLIDES_WAYS.to_vec()),
    "{REGENERATE}"
  );
  assert_eq!(
    lines_of(&conn, way(EUCLIDES_CROSSING)),
    before,
    "one line per way, as the way has it, in the order of the trace"
  );
  assert_eq!(
    rows_of(&conn, &EUCLIDES_WAYS[1..]),
    0,
    "the other ways are absorbed"
  );
}

// 00.14. the three index stages resolve and index and fold nothing: only build, merge and the
// stage itself fold
#[test]
#[ignore]
fn _00_14_the_index_stages_alone_do_not_fold() {
  let w = world();
  let s = extracted(w, "street_merge_index_alone", "2", &[]);
  admin_levels_at(w, &s.dir, "2,4,8,10,12", &[]);

  let stdout = plain(&indexed(w, &s.dir));

  assert!(
    !stdout.contains("merge-admin-levels") && !stdout.contains("street ways into"),
    "{stdout}"
  );
  let conn = s.ledger();
  assert_eq!(street_rows(&conn), STREETS, "{REGENERATE}");
  assert_eq!(traced_rows(&conn), 0);
}

// 00.15. a street is a line, or a fold of lines, even when the way closes on itself
#[test]
#[ignore]
fn _00_15_every_street_is_a_line_or_a_fold_of_lines_even_when_the_way_is_a_ring() {
  let conn = world().open_sqlite();
  let streets: Vec<i64> = conn
    .prepare("SELECT id FROM admin_levels WHERE admin_level = 12")
    .expect("failed to prepare the streets")
    .query_map([], |r| r.get(0))
    .expect("failed to query the streets")
    .map(|r| r.expect("failed to read a street"))
    .collect();
  assert_eq!(streets.len() as i64, STREETS_AFTER, "{REGENERATE}");
  for id in &streets {
    match (geometry_of(&conn, *id), merged_way_ids_of(&conn, *id)) {
      (Geometry::LineString(_), None) => {}
      (Geometry::MultiLineString(lines), Some(ways)) => {
        assert_eq!(lines.0.len(), ways.len(), "street {id}: one way per line");
        assert_eq!(way(ways[0]), *id, "street {id}: its own way comes first");
      }
      (other, ways) => {
        panic!("street {id} is neither a line nor a traced fold: {other:?}, {ways:?}")
      }
    }
  }
  match geometry_of(&conn, way(PRACA_DA_PAZ)) {
    Geometry::LineString(ring) => {
      assert_eq!(ring.0.len(), 31, "the ring of Praça da Paz; {REGENERATE}");
      assert_eq!(
        ring.0.first(),
        ring.0.last(),
        "Praça da Paz closes on itself"
      );
    }
    other => panic!("Praça da Paz must stay a line, got {other:?}"),
  }
}

// 01.00. two different post codes are two streets
#[test]
#[ignore]
fn _01_00_two_different_post_codes_keep_two_streets() {
  let w = world();
  let s = resolved(w, "street_merge_post_codes_differ");
  set_post_codes(
    &s.dir,
    [
      (LOWER_WAY, Some("11000-000")),
      (UPPER_WAY, Some("11000-001")),
    ],
  );

  merged_at(w, &s.dir);

  let conn = s.ledger();
  for osm_id in [LOWER_WAY, UPPER_WAY] {
    assert_eq!(
      count(
        &conn,
        &format!(
          "SELECT COUNT(*) FROM admin_levels WHERE id = {}",
          way(osm_id)
        )
      ),
      1,
      "way {osm_id} keeps its row"
    );
  }
}

// 01.01. a missing post code does not split a street, and the code that exists survives
#[test]
#[ignore]
fn _01_01_a_missing_post_code_does_not_split_a_street() {
  let w = world();
  let s = resolved(w, "street_merge_post_code_missing");
  drive_both_ways(&s.dir, [LOWER_WAY, UPPER_WAY]);
  set_post_codes(&s.dir, [(LOWER_WAY, None), (UPPER_WAY, Some("11000-001"))]);

  merged_at(w, &s.dir);

  let conn = s.ledger();
  let code: Option<String> = column_of(&conn, LOWER_WAY, "post_code");
  assert_eq!(
    code.as_deref(),
    Some("11000-001"),
    "the street takes the code of the way that had one"
  );
  assert_eq!(
    count(
      &conn,
      &format!(
        "SELECT COUNT(*) FROM admin_levels WHERE id = {}",
        way(UPPER_WAY)
      )
    ),
    0
  );
}

// 01.02. a way mapped without the word of its kind folds, and the street takes the full name
#[test]
#[ignore]
fn _01_02_a_missing_street_kind_does_not_split_a_street() {
  let w = world();
  let s = resolved(w, "street_merge_kind_missing");
  drive_both_ways(&s.dir, [LOWER_WAY, UPPER_WAY]);
  set_street_kind(&s.dir, LOWER_WAY, None);

  merged_at(w, &s.dir);

  let conn = s.ledger();
  assert_eq!(
    merged_way_ids_of(&conn, way(LOWER_WAY)),
    Some(vec![LOWER_WAY, UPPER_WAY])
  );
  assert_eq!(
    street_kind_of(&conn, LOWER_WAY),
    Some(RUA),
    "the street takes the kind of the way that had one"
  );
}

// 01.03. brazil merges by the name only: ways of two kinds are one street when one goes on from the
// other, and it takes the kind of most of its length
#[test]
#[ignore]
fn _01_03_two_street_kinds_of_one_name_fold_into_one_street() {
  let w = world();
  let s = resolved(w, "street_merge_two_kinds");
  drive_both_ways(&s.dir, [LOWER_WAY, UPPER_WAY]);
  set_street_kind(&s.dir, LOWER_WAY, Some(AVENIDA));

  merged_at(w, &s.dir);

  let conn = s.ledger();
  assert_eq!(
    merged_way_ids_of(&conn, way(LOWER_WAY)),
    Some(vec![LOWER_WAY, UPPER_WAY])
  );
  assert_eq!(
    street_kind_of(&conn, LOWER_WAY),
    Some(RUA),
    "the street takes the kind of its longest stretch, not the one of its smallest id"
  );
}

// 01.04. the road number of a street survives the fold, whichever of its ways carries it
#[test]
#[ignore]
fn _01_04_a_street_takes_the_road_number_of_the_way_that_had_one() {
  const ROAD: &str = "SP-055";

  let w = world();
  let s = resolved(w, "street_merge_road_ref");
  drive_both_ways(&s.dir, [LOWER_WAY, UPPER_WAY]);
  set_column(&s.dir, LOWER_WAY, "road_ref", None::<&str>);
  set_column(&s.dir, UPPER_WAY, "road_ref", ROAD);

  merged_at(w, &s.dir);

  let conn = s.ledger();
  assert_eq!(rows_of(&conn, &[UPPER_WAY]), 0, "{REGENERATE}");
  let road: Option<String> = column_of(&conn, LOWER_WAY, "road_ref");
  assert_eq!(road.as_deref(), Some(ROAD));
}

// 01.05. two streets of one name that cross are one street under one kind and two under two kinds,
// as the calle 5 and the carrera 5 of a numbered city are
#[test]
#[ignore]
fn _01_05_two_kinds_of_one_name_that_cross_stay_two_streets() {
  let w = world();
  for (scratch_name, kind, rows) in [
    ("street_merge_crossing_one_kind", RUA, 1),
    ("street_merge_crossing_two_kinds", AVENIDA, 2),
  ] {
    let s = resolved(w, scratch_name);
    drive_both_ways(&s.dir, [CROSSED_WAY, CROSSING_WAY]);
    set_column(&s.dir, CROSSING_WAY, "name", NAME_OF_THE_CROSSED_WAY);
    set_street_kind(&s.dir, CROSSING_WAY, Some(kind));

    merged_at(w, &s.dir);

    let conn = s.ledger();
    assert_eq!(
      rows_of(&conn, &[CROSSED_WAY, CROSSING_WAY]),
      rows,
      "the crossing way under the kind {kind}"
    );
    assert_eq!(street_kind_of(&conn, CROSSED_WAY), Some(RUA));
  }
}

// 01.06. a street mapped mostly without the word of its kind goes without it
#[test]
#[ignore]
fn _01_06_a_street_mostly_without_a_kind_takes_none() {
  let w = world();
  let s = resolved(w, "street_merge_kind_mostly_missing");
  drive_both_ways(&s.dir, [LOWER_WAY, UPPER_WAY]);
  set_street_kind(&s.dir, UPPER_WAY, None);

  merged_at(w, &s.dir);

  let conn = s.ledger();
  assert_eq!(
    merged_way_ids_of(&conn, way(LOWER_WAY)),
    Some(vec![LOWER_WAY, UPPER_WAY])
  );
  assert_eq!(street_kind_of(&conn, LOWER_WAY), None);
}

// 01.07. a way extracted again under another kind than its street goes back to the street, which
// keeps its kind
#[test]
#[ignore]
fn _01_07_a_way_extracted_again_under_another_kind_is_absorbed_again() {
  let w = world();
  let s = resolved(w, "street_merge_reextracted_two_kinds");
  drive_both_ways(&s.dir, [LOWER_WAY, UPPER_WAY]);
  set_street_kind(&s.dir, UPPER_WAY, Some(AVENIDA));
  merged_at(w, &s.dir);
  assert_eq!(street_kind_of(&s.ledger(), LOWER_WAY), Some(AVENIDA));

  admin_levels_at(w, &s.dir, "12", &[]);
  assert_eq!(street_kind_of(&s.ledger(), UPPER_WAY), Some(RUA));
  drive_both_ways(&s.dir, [LOWER_WAY, UPPER_WAY]);
  index_at(w, &s.dir, "admin-levels-hierarchy");
  merged_at(w, &s.dir);

  let conn = s.ledger();
  assert_eq!(rows_of(&conn, &[UPPER_WAY]), 0);
  assert_eq!(street_kind_of(&conn, LOWER_WAY), Some(AVENIDA));
}

// 01.08. a way that crosses the rest of its street goes back to it when extracted again, even if the
// street has taken another kind since: the street still holds its line
#[test]
#[ignore]
fn _01_08_a_crossing_way_extracted_again_goes_back_to_a_street_of_another_kind() {
  let w = world();
  let s = resolved(w, "street_merge_reextracted_crossing");
  let ways = [CROSSED_WAY, CROSSING_WAY];
  drive_both_ways(&s.dir, ways);
  set_column(&s.dir, CROSSING_WAY, "name", NAME_OF_THE_CROSSED_WAY);
  merged_at(w, &s.dir);
  assert_eq!(rows_of(&s.ledger(), &ways), 1, "{REGENERATE}");

  admin_levels_at(w, &s.dir, "12", &[]);
  drive_both_ways(&s.dir, ways);
  set_column(&s.dir, CROSSING_WAY, "name", NAME_OF_THE_CROSSED_WAY);
  set_street_kind(&s.dir, CROSSED_WAY, Some(AVENIDA));
  index_at(w, &s.dir, "admin-levels-hierarchy");
  merged_at(w, &s.dir);

  let conn = s.ledger();
  assert_eq!(rows_of(&conn, &ways), 1);
  assert_eq!(street_kind_of(&conn, CROSSED_WAY), Some(AVENIDA));
}

// 02.00. it needs a resolved hierarchy: without one it says so and changes nothing
#[test]
#[ignore]
fn _02_00_it_refuses_a_database_without_a_hierarchy() {
  let w = world();
  let s = extracted(w, "street_merge_no_hierarchy", "2", &[]);
  admin_levels_at(w, &s.dir, "2,4,8,10,12", &[]);

  let out = merge_refused(w, &s.dir);

  assert_refused(
    &out,
    "optimize-merge-admin-levels requires index-admin-levels-hierarchy",
  );
  assert_eq!(
    count(
      &s.ledger(),
      "SELECT COUNT(*) FROM admin_levels WHERE admin_level = 12"
    ),
    STREETS,
    "{REGENERATE}"
  );
}

// 02.01. it needs rows to fold: an empty database has no hierarchy to require
#[test]
#[ignore]
fn _02_01_it_refuses_an_empty_database() {
  let w = world();
  let s = extracted(w, "street_merge_empty", "2", &[]);

  let out = merge_refused(w, &s.dir);

  assert_refused(&out, "no base in");
}

// 02.02. it needs the hierarchy to cover every row: the ways extracted again after a fold have no
// edge yet, and it refuses until the hierarchy is resolved again
#[test]
#[ignore]
fn _02_02_it_refuses_a_hierarchy_that_no_longer_covers_every_row() {
  let w = world();
  let s = resolved(w, "street_merge_stale_hierarchy");
  merged_at(w, &s.dir);
  admin_levels_at(w, &s.dir, "12", &[]);
  let before = snapshot(&s.ledger());

  let out = merge_refused(w, &s.dir);

  assert_refused(
    &out,
    "optimize-merge-admin-levels requires index-admin-levels-hierarchy",
  );
  assert_eq!(
    snapshot(&s.ledger()),
    before,
    "a refused run writes nothing"
  );
  assert_eq!(street_rows(&s.ledger()), STREETS, "{REGENERATE}");
}

// 02.03. a way whose geometry cannot be read warns and is left alone, and the rest still fold: the
// blob never reaches the real pipeline
#[test]
#[ignore]
fn _02_03_a_way_with_an_unreadable_geometry_is_left_alone_and_the_rest_fold() {
  let w = world();
  let s = resolved(w, "street_merge_unreadable_geometry");
  let shortened = writable(&s.dir)
    .execute(
      "UPDATE admin_levels SET wkb = x'0001' WHERE id = ?1",
      [way(UPPER_WAY)],
    )
    .expect("failed to shorten the blob");
  assert_eq!(shortened, 1, "{REGENERATE}");

  let out = merged_at(w, &s.dir);

  assert!(out.stderr.contains("TWKB decode failed"), "{}", out.stderr);
  let conn = s.ledger();
  assert_eq!(
    merged_way_ids_of(&conn, way(LOWER_WAY)),
    None,
    "its only neighbour has no line to touch"
  );
  assert_eq!(
    rows_of(&conn, &[UPPER_WAY]),
    1,
    "the way that cannot be read keeps its row"
  );
  assert_eq!(traced_rows(&conn), PIECES - 1, "{REGENERATE}");
}

// 03.00. the answer names the ways of a folded street and of nothing else
#[test]
#[ignore]
fn _03_00_the_answer_names_the_ways_of_a_folded_street_and_of_nothing_else() {
  let w = world();
  let s = resolved(w, "street_merge_answer_trace");
  indexed_and_merged(w, &s.dir);
  let trace_at = |level: u64| -> Option<serde_json::Value> {
    let result = query_at(w, &s.dir, EUCLIDES_GONZAGA_QUERY);
    level_at(&matches(&result)[0], level)
      .unwrap_or_else(|| panic!("the top match has no level {level}; {REGENERATE}"))
      .get("osm_merged_way_ids")
      .cloned()
  };
  assert_eq!(trace_at(12), Some(serde_json::json!(EUCLIDES_WAYS)));
  assert_eq!(
    trace_at(10),
    None,
    "an area that is not a fold carries no key"
  );
}
