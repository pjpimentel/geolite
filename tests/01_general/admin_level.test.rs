use std::collections::BTreeSet;
use std::path::Path;

use crate::common::harness::{assert_in_order, output, plain, query_at, world};
use crate::common::query::{first, levels_of, matches, name_at};
use crate::extract::{REGENERATE, count, extracted, scratch, stage};
use crate::general::world;

const SANTOS_RELATION: u64 = 298_442;
const SANTOS_ID: i64 = 596_885;
const COUNTRY_STATE_CITY: i64 = 40;
const EVERY_EDGE: i64 = 12_010;

pub(crate) fn admin_levels_at(w: &world, dir: &Path, levels: &str, extra: &[&str]) -> output {
  let mut args = vec!["exec", "extract-osm-admin-levels", "--admin-level", levels];
  args.extend_from_slice(extra);
  stage(w, dir, &args)
}

pub(crate) fn index_at(w: &world, dir: &Path, index: &str) -> output {
  let name = format!("index-{index}");
  stage(w, dir, &["exec", &name])
}

// the three index stages in order, with their stdout joined
pub(crate) fn indexed(w: &world, dir: &Path) -> String {
  ["admin-levels-hierarchy", "addresses", "coordinates"]
    .iter()
    .map(|index| index_at(w, dir, index).stdout)
    .collect()
}

fn level_counts(conn: &rusqlite::Connection) -> Vec<(u8, i64)> {
  conn
    .prepare(
      "SELECT admin_level, COUNT(*) FROM admin_levels GROUP BY admin_level ORDER BY admin_level",
    )
    .expect("failed to prepare")
    .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
    .expect("failed to query")
    .map(|r| r.expect("failed to read a level count"))
    .collect()
}

// the ids of the rows at these levels, in order: equal strings mean the same rows
fn ids(conn: &rusqlite::Connection, levels: &str) -> String {
  conn
    .query_row(
      &format!(
        "SELECT COALESCE(GROUP_CONCAT(id, ','), '') \
         FROM (SELECT id FROM admin_levels WHERE admin_level IN ({levels}) ORDER BY id)"
      ),
      [],
      |r| r.get(0),
    )
    .expect("failed to list the ids")
}

fn ledger_count(conn: &rusqlite::Connection) -> Option<i64> {
  conn
    .query_row("SELECT admin_levels_count FROM osm_pbf_files", [], |r| {
      r.get(0)
    })
    .expect("failed to read the ledger")
}

fn hierarchy_rows(conn: &rusqlite::Connection) -> Vec<(i64, Option<i64>)> {
  conn
    .prepare(
      "SELECT admin_level_id, NULLIF(parent_id, 0) \
       FROM admin_levels_hierarchy ORDER BY admin_level_id, parent_id",
    )
    .expect("failed to prepare")
    .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
    .expect("failed to query")
    .map(|r| r.expect("failed to read a hierarchy row"))
    .collect()
}

fn hierarchy_count(s: &scratch) -> i64 {
  count(&s.ledger(), "SELECT COUNT(*) FROM admin_levels_hierarchy")
}

fn rtree_count(s: &scratch) -> i64 {
  count(&s.ledger(), "SELECT COUNT(*) FROM admin_levels_rtree")
}

fn way_ids(conn: &rusqlite::Connection, sql: &str, params: impl rusqlite::Params) -> BTreeSet<i64> {
  conn
    .prepare(sql)
    .expect("failed to prepare")
    .query_map(params, |r| r.get(0))
    .expect("failed to query")
    .map(|r| r.expect("failed to read a way id"))
    .collect()
}

fn ways_at_level(conn: &rusqlite::Connection, level: u8) -> BTreeSet<i64> {
  const SQL_WAYS_AT_LEVEL: &str = "
    SELECT way_id
    FROM admin_levels
    WHERE admin_level = ?1
      AND way_id IS NOT NULL
  ";

  way_ids(conn, SQL_WAYS_AT_LEVEL, [level])
}

// the named ways of the osm data that a rule selects, the rule written as sql over the payload
fn named_ways_where(conn: &rusqlite::Connection, rule: &str) -> BTreeSet<i64> {
  let sql = format!(
    "
    SELECT id
    FROM osm_ways
    WHERE JSON_EXTRACT(payload, '$.tags.name') IS NOT NULL
      AND ({rule})
    "
  );
  way_ids(conn, &sql, [])
}

fn assert_same_ways(actual: &BTreeSet<i64>, expected: &BTreeSet<i64>) {
  let missing: Vec<&i64> = expected.difference(actual).take(5).collect();
  let extra: Vec<&i64> = actual.difference(expected).take(5).collect();
  assert!(
    missing.is_empty() && extra.is_empty(),
    "ways the rule selects but the level lacks: {missing:?}; rows the rule does not select: {extra:?}"
  );
}

// 00.00. the stage is incremental: a second run finds every candidate already processed
#[test]
#[ignore]
fn _00_00_re_running_the_stage_finds_nothing_remaining() {
  let w = world();
  let s = extracted(w, "admin_level_rerun", "2", &[]);
  admin_levels_at(w, &s.dir, "2,4,8", &[]);
  let before = ids(&s.ledger(), "2,4,8");
  assert_eq!(
    count(&s.ledger(), "SELECT COUNT(*) FROM admin_levels"),
    COUNTRY_STATE_CITY,
    "{REGENERATE}"
  );

  let again = plain(&admin_levels_at(w, &s.dir, "2,4,8", &[]).stdout);
  for line in [
    "1 found",
    "0 remaining",
    "skipping city — nothing to extract",
  ] {
    assert!(again.contains(line), "missing {line:?} in:\n{again}");
  }
  assert_eq!(
    ids(&s.ledger(), "2,4,8"),
    before,
    "a rerun must not change the rows"
  );
}

// 00.01. levels add up across runs, and the ledger counts what the table holds
#[test]
#[ignore]
fn _00_01_levels_add_up_across_runs_and_the_ledger_follows() {
  let w = world();
  let s = extracted(w, "admin_level_add_up", "2", &[]);

  admin_levels_at(w, &s.dir, "2,4", &[]);
  assert_eq!(
    level_counts(&s.ledger()),
    vec![(2, 1), (4, 27)],
    "{REGENERATE}"
  );
  assert_eq!(ledger_count(&s.ledger()), Some(28));
  let country_and_states = ids(&s.ledger(), "2,4");

  admin_levels_at(w, &s.dir, "8", &[]);
  assert_eq!(level_counts(&s.ledger()), vec![(2, 1), (4, 27), (8, 12)]);
  assert_eq!(ledger_count(&s.ledger()), Some(COUNTRY_STATE_CITY));
  assert_eq!(
    ids(&s.ledger(), "2,4"),
    country_and_states,
    "the levels of the first run must survive the second"
  );
}

// 00.02. --recreate starts over with the levels of that run only
#[test]
#[ignore]
fn _00_02_recreate_keeps_only_the_levels_of_the_run() {
  let w = world();
  let s = extracted(w, "admin_level_recreate", "2", &[]);
  admin_levels_at(w, &s.dir, "2,4,8", &[]);

  admin_levels_at(w, &s.dir, "8", &["--recreate"]);
  assert_eq!(level_counts(&s.ledger()), vec![(8, 12)], "{REGENERATE}");
  assert_eq!(ledger_count(&s.ledger()), Some(12));
}

// 00.03. --recreate takes the derived tables down with the areas
#[test]
#[ignore]
fn _00_03_recreate_empties_the_hierarchy_and_the_rtree() {
  let w = world();
  let s = extracted(w, "admin_level_recreate_derived", "2", &[]);
  admin_levels_at(w, &s.dir, "2,4,8", &[]);
  indexed(w, &s.dir);
  assert_eq!(hierarchy_count(&s), COUNTRY_STATE_CITY, "{REGENERATE}");
  assert_eq!(rtree_count(&s), COUNTRY_STATE_CITY);
  assert!(s.dir.join("br/index.tantivy").is_dir());

  admin_levels_at(w, &s.dir, "8", &["--recreate"]);
  assert_eq!(
    hierarchy_count(&s),
    0,
    "the hierarchy is derived from the areas"
  );
  assert_eq!(rtree_count(&s), 0, "the rtree is derived from the areas");
  assert_eq!(count(&s.ledger(), "SELECT COUNT(*) FROM admin_levels"), 12);
}

// 00.04. the stage names every level it runs by its place on the scale
#[test]
#[ignore]
fn _00_04_the_stage_names_every_level_of_the_scale() {
  let w = world();
  let s = extracted(w, "admin_level_names", "2", &[]);
  let out = plain(&admin_levels_at(w, &s.dir, "1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 14", &[]).stdout);

  let headers = [
    "level 1 (continent)",
    "level 2 (country)",
    "level 3 (region)",
    "level 4 (state)",
    "level 5 (district)",
    "level 6 (county)",
    "level 7 (municipality)",
    "level 8 (city)",
    "level 9 (locality)",
    "level 10 (neighborhood)",
    "level 12 (street)",
    "level 14 (address)",
  ];
  let positions: Vec<usize> = headers
    .iter()
    .map(|h| {
      out
        .find(h)
        .unwrap_or_else(|| panic!("missing {h:?} in:\n{out}"))
    })
    .collect();
  assert!(
    positions.windows(2).all(|p| p[0] < p[1]),
    "the levels run in the order given"
  );
  for line in ["1 country in", "27 state in", "12 city in"] {
    assert!(
      out.contains(line),
      "missing {line:?} in:\n{out}\n{REGENERATE}"
    );
  }
}

// 00.05. a stored level outside the scale is a defence, not a path: the row is skipped aloud
#[test]
#[ignore]
fn _00_05_a_row_outside_the_scale_is_skipped_with_a_warning() {
  let w = world();
  let s = extracted(w, "admin_level_off_the_scale", "2", &[]);
  admin_levels_at(w, &s.dir, "2,4,8", &[]);
  {
    let conn = rusqlite::Connection::open(s.dir.join("br/data.sqlite3"))
      .expect("failed to open the scratch database for writing");
    let changed = conn
      .execute(
        "UPDATE admin_levels SET admin_level = 11 WHERE relation_id = ?1",
        [SANTOS_RELATION],
      )
      .expect("failed to write the level outside the scale");
    assert_eq!(changed, 1, "{REGENERATE}");
  }

  let out = index_at(w, &s.dir, "admin-levels-hierarchy");
  let warning =
    format!("warn: admin_levels row {SANTOS_ID} carries level 11, outside the scale; skipped");
  assert!(out.stderr.contains(&warning), "stderr: {}", out.stderr);
  assert_eq!(
    hierarchy_count(&s),
    COUNTRY_STATE_CITY - 1,
    "every area but the skipped one gets a hierarchy row"
  );
}

// 00.06. the default include of level 10 is exactly the named ways tagged place=neighbourhood or
// place=suburb, and the fixture brings both values
#[test]
#[ignore]
fn _00_06_level_10_takes_exactly_the_named_place_neighbourhood_and_suburb_ways() {
  const INCLUDED: &str = "JSON_EXTRACT(payload, '$.tags.place') IN ('neighbourhood', 'suburb')";

  let w = world();
  let s = extracted(w, "rules_level_ten", "2", &[]);
  admin_levels_at(w, &s.dir, "10", &[]);

  let data = s.osm_data();
  assert_same_ways(
    &ways_at_level(&s.ledger(), 10),
    &named_ways_where(&data, INCLUDED),
  );
  for value in ["neighbourhood", "suburb"] {
    let rule = format!("JSON_EXTRACT(payload, '$.tags.place') = '{value}'");
    assert!(
      !named_ways_where(&data, &rule).is_empty(),
      "the fixture holds a named place={value} way; {REGENERATE}"
    );
  }
}

// 00.07. level 12 is the named ways that are a road or a square, whatever else they are tagged: the
// ways that only have a name, and the highways that are no road, stay out, and each rule bites on the
// fixture
#[test]
#[ignore]
fn _00_07_level_12_takes_the_named_roads_and_squares_only() {
  const HIGHWAY: &str = "JSON_EXTRACT(payload, '$.tags.highway') IS NOT NULL";
  const SQUARE: &str = "JSON_EXTRACT(payload, '$.tags.place') = 'square'";
  const EXCLUDED: &str = "
    JSON_EXTRACT(payload, '$.tags.highway') IN (
      'bus_stop', 'corridor', 'planned', 'platform', 'proposed', 'rest_area', 'services'
    )
  ";
  const NOT_A_STREET: &str = "
    JSON_EXTRACT(payload, '$.tags.place') IN ('neighbourhood', 'suburb')
    OR JSON_EXTRACT(payload, '$.tags.building') IS NOT NULL
  ";

  let w = world();
  let s = extracted(w, "rules_level_twelve", "2", &[]);
  admin_levels_at(w, &s.dir, "12", &[]);

  let data = s.osm_data();
  let included = format!("({HIGHWAY} OR COALESCE({SQUARE}, 0))");
  let excluded = format!("COALESCE(({EXCLUDED}), 0) OR COALESCE(({NOT_A_STREET}), 0)");
  assert_same_ways(
    &ways_at_level(&s.ledger(), 12),
    &named_ways_where(&data, &format!("{included} AND NOT ({excluded})")),
  );
  for rule in [
    HIGHWAY,
    SQUARE,
    EXCLUDED,
    NOT_A_STREET,
    &format!("NOT {included}"),
  ] {
    assert!(
      !named_ways_where(&data, rule).is_empty(),
      "the fixture holds a named way where {rule}; {REGENERATE}"
    );
  }
}

// 01.00. the rtree is filled by its own stage, one box per row, and rebuilt from scratch each time
#[test]
#[ignore]
fn _01_00_index_coordinates_boxes_every_row_and_is_idempotent() {
  let w = world();
  let s = extracted(w, "admin_level_rtree", "2", &[]);
  admin_levels_at(w, &s.dir, "2,4,8", &[]);
  assert_eq!(rtree_count(&s), 0, "extraction leaves the rtree empty");

  index_at(w, &s.dir, "coordinates");
  assert_eq!(rtree_count(&s), COUNTRY_STATE_CITY, "{REGENERATE}");
  index_at(w, &s.dir, "coordinates");
  assert_eq!(
    rtree_count(&s),
    COUNTRY_STATE_CITY,
    "a rerun rebuilds the same boxes"
  );
}

// 02.00. peers resolve in parallel and streets in pages, and the result never depends on it
#[test]
#[ignore]
fn _02_00_the_hierarchy_stage_is_deterministic() {
  let w = world();
  let s = extracted(w, "admin_level_hierarchy_twice", "2", &[]);
  admin_levels_at(w, &s.dir, "2,4,8,10,12", &[]);

  index_at(w, &s.dir, "admin-levels-hierarchy");
  let first_run = hierarchy_rows(&s.ledger());
  assert_eq!(first_run.len() as i64, EVERY_EDGE, "{REGENERATE}");

  index_at(w, &s.dir, "admin-levels-hierarchy");
  assert!(
    hierarchy_rows(&s.ledger()) == first_run,
    "the second run must write the same edges"
  );
}

// 02.02. each index stage names what it finished, in order
#[test]
#[ignore]
fn _02_02_each_index_stage_names_what_it_finished() {
  let w = world();
  let s = extracted(w, "index_every_stage", "2", &[]);
  admin_levels_at(w, &s.dir, "2,4,8", &[]);

  let stdout = plain(&indexed(w, &s.dir));
  assert_in_order(
    &stdout,
    &[
      "clearing hierarchy",
      "indexed hierarchy in",
      "clearing addresses",
      "indexed addresses in",
      "clearing coordinates",
      "indexed coordinates in",
    ],
  );
}

// 02.01. the hierarchy row, not the area, is the unit of search
#[test]
#[ignore]
fn _02_01_the_search_index_is_built_from_the_hierarchy_rows() {
  let w = world();
  let s = extracted(w, "admin_level_search_source", "2", &[]);
  admin_levels_at(w, &s.dir, "2,4,8", &[]);

  let refused = w.geolite_in(&s.dir, &["exec", "index-addresses"]);
  assert_eq!(refused.status, 1, "stderr: {}", refused.stderr);
  assert!(
    refused
      .stderr
      .contains("index-addresses requires index-admin-levels-hierarchy"),
    "without hierarchy rows there is nothing to index, stderr: {}",
    refused.stderr
  );

  index_at(w, &s.dir, "admin-levels-hierarchy");
  index_at(w, &s.dir, "addresses");
  let found = query_at(w, &s.dir, "santos");
  let top = first(&found);
  assert_eq!(levels_of(top).last(), Some(&8));
  assert_eq!(name_at(top, 8).as_deref(), Some("Santos"));
}

// 03.00. a geometry the column cannot read warns and answers nothing, instead of taking the query
// down: neither shape reaches the real pipeline
#[test]
#[ignore]
fn _03_00_an_unreadable_geometry_warns_and_drops_the_row() {
  let w = world();
  let s = extracted(w, "admin_level_unreadable_geometry", "2", &[]);
  admin_levels_at(w, &s.dir, "2,4,8", &[]);
  indexed(w, &s.dir);
  {
    let conn = rusqlite::Connection::open(s.dir.join("br/data.sqlite3"))
      .expect("failed to open the scratch database for writing");
    conn
      .execute(
        "UPDATE admin_levels SET wkb = x'0001' WHERE admin_level = 8 AND name = 'Santos'",
        [],
      )
      .expect("failed to shorten the blob");
    conn
      .execute(
        "UPDATE admin_levels SET wkb = randomblob(60) WHERE admin_level = 4 AND name = 'São Paulo'",
        [],
      )
      .expect("failed to scramble the blob");
  }

  for (query, unreadable, warning) in [
    ("santos", "Santos", "TWKB decode failed"),
    ("sao paulo", "São Paulo", "TWKB decode failed"),
  ] {
    let out = w.geolite_in(&s.dir, &["query", query]);
    assert_eq!(out.status, 0, "the query must answer: {}", out.stderr);
    assert!(
      out.stderr.contains(warning),
      "{query:?} must warn {warning:?}:\n{}",
      out.stderr
    );
    let answer: serde_json::Value =
      serde_json::from_str(&out.stdout).expect("the query must print json");
    for m in matches(&answer) {
      let leaf = levels_of(m).last().copied().unwrap_or_default();
      assert_ne!(
        name_at(m, leaf).as_deref(),
        Some(unreadable),
        "an area without a readable geometry cannot be a match"
      );
    }
  }
}
