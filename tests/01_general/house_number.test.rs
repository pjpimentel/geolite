use std::path::Path;

use crate::admin_level::{admin_levels_at, index_at};
use crate::common::harness::{decode_wkb, output, plain, query_at, relabel_country, world};
use crate::common::house_numbers::{append, synthetic};
use crate::common::query::{first, levels_of, matches, street_way};
use crate::extract::{REGENERATE, count, extracted, scratch, stage};
use crate::general::world;
use crate::street_merge::{
  APART_WAYS, LOWER_WAY, indexed_and_merged, resolved, set_column, set_street_kind, way,
};
use geo::{Distance, Euclidean, Geometry, Point};
use serde_json::{Value, json};

pub(crate) const HOUSE_NUMBERS: i64 = 473;
const NAMED_BY_THE_NODE: i64 = 444;
const SUFFIXED: &str = "40A";
const BRAZIL_DROPS: &str = "'s/n', 'sn', 's/nº', 's/no', 's/n.', 's n'";
const NUMBERED_STREET: &str = "rua januario dos santos, santos";
const NUMBERED_STREET_ID: i64 = 256_305_358;
const INJECTED_STREET: &str = "Rua Januário dos Santos";
const INJECTED_POINT: (f64, f64) = (-23.98202, -46.31005);
pub(crate) const FIRST_INJECTED_NODE: i64 = 9_000_000_001;
pub(crate) const NODE_OF_197: u64 = 2_061_634_141;
const WILLIAN_SPEERS: u64 = 186_405_691;
const NODE_OF_WILLIAN_SPEERS: u64 = 10_536_279_893;

pub(crate) fn house_numbers_at(w: &world, dir: &Path, extra: &[&str]) -> output {
  let mut args = vec!["exec", "extract-osm-house-numbers"];
  args.extend_from_slice(extra);
  stage(w, dir, &args)
}

// the three stages of the file, then the streets, in a scratch of its own
fn streets(w: &world, name: &str) -> scratch {
  let s = extracted(w, name, "2", &[]);
  admin_levels_at(w, &s.dir, "12", &[]);
  s
}

// the streets and the house numbers of the fixture
pub(crate) fn linked(w: &world, name: &str) -> (scratch, output) {
  let s = streets(w, name);
  let out = house_numbers_at(w, &s.dir, &[]);
  (s, out)
}

// the streets and the house numbers of a scratch, indexed so that the scratch can be queried
pub(crate) fn indexed(w: &world, name: &str) -> scratch {
  let (s, _) = linked(w, name);
  for index in ["admin-levels-hierarchy", "addresses"] {
    index_at(w, &s.dir, index);
  }
  s
}

fn asked(w: &world, dir: &Path, number: &str) -> Value {
  query_at(w, dir, &format!("{NUMBERED_STREET} {number}"))
}

fn extracted_line(stdout: &str, inserted: i64) -> bool {
  plain(stdout).contains(&format!("extracted {inserted} house numbers in"))
}

// the linked node ids, in order: equal strings mean the same links
fn node_ids(conn: &rusqlite::Connection) -> String {
  conn
    .query_row(
      "SELECT COALESCE(GROUP_CONCAT(node_id, ','), '') \
       FROM (SELECT node_id FROM house_numbers ORDER BY node_id)",
      [],
      |r| r.get(0),
    )
    .expect("failed to list the node ids")
}

// the numbers linked to the street their node names
fn linked_to_the_street_named(conn: &rusqlite::Connection) -> i64 {
  count(
    conn,
    "SELECT COUNT(*) FROM house_numbers h \
     JOIN admin_levels a ON a.id = h.admin_level_id \
     JOIN osm_data.osm_nodes n ON n.id = h.node_id \
     WHERE CASE \
       WHEN a.street_kind IS NULL THEN LOWER(n.payload->>'tags'->>'addr:street') \
       ELSE SUBSTR(LOWER(n.payload->>'tags'->>'addr:street'), -LENGTH(a.name) - 1) \
     END = CASE WHEN a.street_kind IS NULL THEN '' ELSE ' ' END || LOWER(a.name)",
  )
}

fn ledger_count(conn: &rusqlite::Connection) -> Option<i64> {
  conn
    .query_row("SELECT house_numbers_count FROM osm_pbf_files", [], |r| {
      r.get(0)
    })
    .expect("failed to read the ledger")
}

fn assert_full_table(s: &scratch) {
  let conn = s.ledger();
  assert_eq!(
    count(&conn, "SELECT COUNT(*) FROM house_numbers"),
    HOUSE_NUMBERS,
    "{REGENERATE}"
  );
  assert_eq!(
    ledger_count(&conn),
    Some(HOUSE_NUMBERS),
    "the ledger must follow the table"
  );
}

fn street_of(s: &scratch, node: u64) -> i64 {
  count(
    &s.ledger(),
    &format!("SELECT admin_level_id FROM house_numbers WHERE node_id = {node}"),
  )
}

// one node per number on the numbered street: the shapes the fixture never brings
pub(crate) fn inject(s: &scratch, numbers: &[&str]) {
  const SQL_INSERT_NODE: &str = "
    INSERT INTO osm_nodes (
      id,
      osm_pbf_chunk_id,
      payload
    ) VALUES (
      ?1,
      NULL,
      JSONB(?2)
    )
  ";

  let conn = rusqlite::Connection::open(s.dir.join("osm_data.sqlite3"))
    .expect("failed to open the scratch osm data for writing");
  for (offset, number) in numbers.iter().enumerate() {
    let payload = json!({
      "lat": INJECTED_POINT.0,
      "lon": INJECTED_POINT.1,
      "tags": { "addr:housenumber": number, "addr:street": INJECTED_STREET }
    })
    .to_string();
    conn
      .execute(
        SQL_INSERT_NODE,
        rusqlite::params![FIRST_INJECTED_NODE + offset as i64, payload],
      )
      .expect("failed to insert the node");
  }
}

// the streets of the fixture, then the numbers injected, then the house numbers through the real
// stage
pub(crate) fn injected(w: &world, name: &str, numbers: &[&str]) -> (scratch, output) {
  let s = streets(w, name);
  inject(&s, numbers);
  let out = house_numbers_at(w, &s.dir, &[]);
  (s, out)
}

pub(crate) fn injected_numbers(conn: &rusqlite::Connection, count: usize) -> Vec<(i64, String)> {
  const SQL_INJECTED_NUMBERS: &str = "
    SELECT node_id, number
    FROM house_numbers
    WHERE node_id >= ?1
      AND node_id < ?2
    ORDER BY node_id
  ";

  conn
    .prepare(SQL_INJECTED_NUMBERS)
    .expect("failed to prepare")
    .query_map(
      [FIRST_INJECTED_NODE, FIRST_INJECTED_NODE + count as i64],
      |r| Ok((r.get(0)?, r.get(1)?)),
    )
    .expect("failed to query")
    .map(|r| r.expect("failed to read a house number"))
    .collect()
}

// 00.00. the stage links every candidate it can and names the count it stored
#[test]
#[ignore]
fn _00_00_the_stage_links_every_candidate_it_can_and_names_the_count() {
  let w = world();
  let (s, out) = linked(w, "house_number_stage");
  assert!(
    extracted_line(&out.stdout, HOUSE_NUMBERS),
    "{REGENERATE}:\n{}",
    out.stdout
  );
  assert_full_table(&s);
  let conn = s.ledger();
  assert_eq!(
    count(
      &conn,
      "SELECT COUNT(*) FROM house_numbers h \
       LEFT JOIN admin_levels a ON a.id = h.admin_level_id WHERE a.id IS NULL"
    ),
    0,
    "every house number must point at a street row"
  );
}

// 00.01. a rerun finds every node already linked: nothing is inserted, nothing changes
#[test]
#[ignore]
fn _00_01_re_running_the_stage_inserts_nothing_and_keeps_the_rows() {
  let w = world();
  let (s, _) = linked(w, "house_number_rerun");
  let before = node_ids(&s.ledger());
  let again = house_numbers_at(w, &s.dir, &[]);
  assert!(
    extracted_line(&again.stdout, 0),
    "a rerun inserts nothing:\n{}",
    again.stdout
  );
  assert_eq!(
    node_ids(&s.ledger()),
    before,
    "a rerun must not change the rows"
  );
  assert_full_table(&s);
}

// 00.02. --recreate empties the table and links the same nodes again
#[test]
#[ignore]
fn _00_02_recreate_rebuilds_the_same_links() {
  let w = world();
  let (s, _) = linked(w, "house_number_recreate");
  let before = node_ids(&s.ledger());
  let rebuilt = house_numbers_at(w, &s.dir, &["--recreate"]);
  assert!(
    extracted_line(&rebuilt.stdout, HOUSE_NUMBERS),
    "recreate starts from an empty table:\n{}",
    rebuilt.stdout
  );
  assert_eq!(
    node_ids(&s.ledger()),
    before,
    "recreate must link the same nodes"
  );
  assert_full_table(&s);
}

// 00.03. what is stored is the canonical form: trimmed, suffix upper case, no non-values
#[test]
#[ignore]
fn _00_03_stored_numbers_are_canonical() {
  let w = world();
  let (s, _) = linked(w, "house_number_canonical");
  let conn = s.ledger();
  let non_values = format!("LOWER(number) IN ({BRAZIL_DROPS})");
  let stored: [(&str, &str); 4] = [
    ("an untrimmed number", "number <> TRIM(number)"),
    ("an empty number", "number = ''"),
    (
      "a lower-case suffix",
      "number GLOB '[0-9]*[a-z]' AND number NOT GLOB '*[^0-9a-z]*'",
    ),
    ("a non-value", &non_values),
  ];
  for (what, predicate) in stored {
    assert_eq!(
      count(
        &conn,
        &format!("SELECT COUNT(*) FROM house_numbers WHERE {predicate}")
      ),
      0,
      "{what} was stored"
    );
  }
  assert_eq!(
    count(
      &conn,
      &format!("SELECT COUNT(*) FROM house_numbers WHERE number = '{SUFFIXED}'")
    ),
    1,
    "{REGENERATE}"
  );
}

// 00.04. every stored point is the candidate projected onto its street
#[test]
#[ignore]
fn _00_04_every_stored_point_lies_on_its_street() {
  let w = world();
  let (s, _) = linked(w, "house_number_geometry");
  let conn = s.ledger();
  let rows: Vec<(Vec<u8>, Vec<u8>, u8)> = conn
    .prepare(
      "SELECT h.wkb, a.wkb, a.admin_level FROM house_numbers h \
       JOIN admin_levels a ON a.id = h.admin_level_id",
    )
    .expect("failed to prepare")
    .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
    .expect("failed to query")
    .map(|r| r.expect("failed to read a link"))
    .collect();
  assert_eq!(rows.len() as i64, HOUSE_NUMBERS, "{REGENERATE}");
  for (point, street, level) in rows {
    assert_eq!(level, 12, "a house number hangs from a street");
    let (Geometry::Point(point), Geometry::LineString(street)) =
      (decode_wkb(&point), decode_wkb(&street))
    else {
      panic!("a house number is a point and a street is a line");
    };
    assert!(
      Euclidean.distance(&point, &street) < 1e-5,
      "the stored point must lie on its street, within the 1e-5 degree grid it is stored on"
    );
  }
}

// 00.05. a link by name points at the street whose name the node carries
#[test]
#[ignore]
fn _00_05_a_link_by_name_names_the_street_the_node_names() {
  let w = world();
  let (s, _) = linked(w, "house_number_by_name");
  let conn = s.ledger();
  assert_eq!(
    linked_to_the_street_named(&conn),
    NAMED_BY_THE_NODE,
    "{REGENERATE}"
  );
}

// 00.06. the numbers are stored street by street, and those of a street in node id order
#[test]
#[ignore]
fn _00_06_the_numbers_of_a_street_are_written_in_node_id_order() {
  let w = world();
  let (s, _) = linked(w, "house_number_order");
  assert_eq!(
    count(
      &s.ledger(),
      "SELECT COUNT(*) FROM house_numbers a \
       JOIN house_numbers b ON b.id = a.id + 1 \
       WHERE (b.admin_level_id, b.node_id) <= (a.admin_level_id, a.node_id)"
    ),
    0,
    "{REGENERATE}"
  );
}

// 00.07. a stage with no candidate at all reports zero and writes nothing
#[test]
#[ignore]
fn _00_07_a_stage_without_candidates_reports_zero() {
  let w = world();
  let s = extracted(
    w,
    "house_number_no_candidates",
    "2",
    &["--tags-ignore-list", "addr:housenumber"],
  );
  admin_levels_at(w, &s.dir, "12", &[]);
  let out = house_numbers_at(w, &s.dir, &[]);
  assert!(
    extracted_line(&out.stdout, 0),
    "a stage without candidates reports zero:\n{}",
    out.stdout
  );
  assert_eq!(count(&s.ledger(), "SELECT COUNT(*) FROM house_numbers"), 0);
}

// 00.08. the intermediary data is what the numbers are linked from: deleting it before the link
// is refused
#[test]
#[ignore]
fn _00_08_the_intermediary_data_cannot_be_deleted_before_the_house_numbers_are_linked() {
  let w = world();
  let s = extracted(w, "house_number_delete_before_link", "2", &[]);
  admin_levels_at(w, &s.dir, "2,4,8,10,12", &[]);
  index_at(w, &s.dir, "admin-levels-hierarchy");
  let out = w.geolite_in(&s.dir, &["exec", "optimize-delete-intermediary-data"]);
  assert_eq!(out.status, 1, "stderr: {}", out.stderr);
  assert!(
    out
      .stderr
      .contains("optimize-delete-intermediary-data requires extract-osm-house-numbers"),
    "stderr: {}",
    out.stderr
  );
  assert!(s.dir.join("osm_data.sqlite3").is_file());
}

// 00.09. a street mapped without the word of its kind keeps the number that names it in full, even
// with another street nearer
#[test]
#[ignore]
fn _00_09_a_missing_street_kind_does_not_move_a_number_to_another_street() {
  let w = world();
  let s = streets(w, "house_number_street_without_kind");
  set_street_kind(&s.dir, WILLIAN_SPEERS, None);
  house_numbers_at(w, &s.dir, &[]);

  assert_eq!(street_of(&s, NODE_OF_WILLIAN_SPEERS), way(WILLIAN_SPEERS));
}

// 00.10. a number whose node names the street without the word of its kind is linked to that street,
// even with another street nearer
#[test]
#[ignore]
fn _00_10_a_number_that_names_no_street_kind_is_linked_to_the_street_of_that_name() {
  const SQL_NAME_WITHOUT_KIND: &str = "
    UPDATE osm_nodes
    SET payload = JSONB_SET(payload, '$.tags.\"addr:street\"', 'Willian Speers')
    WHERE id = ?1
  ";

  let w = world();
  let s = streets(w, "house_number_node_without_kind");
  let renamed = rusqlite::Connection::open(s.dir.join("osm_data.sqlite3"))
    .expect("failed to open the scratch osm data for writing")
    .execute(SQL_NAME_WITHOUT_KIND, [NODE_OF_WILLIAN_SPEERS])
    .expect("failed to rename the street of the node");
  assert_eq!(renamed, 1, "{REGENERATE}");
  house_numbers_at(w, &s.dir, &[]);

  assert_eq!(street_of(&s, NODE_OF_WILLIAN_SPEERS), way(WILLIAN_SPEERS));
}

// 00.11. of the streets of one kind and name, a number is linked to the nearest
#[test]
#[ignore]
fn _00_11_a_number_is_linked_to_the_nearest_street_of_its_name() {
  const SQL_LINKS: &str = "
    SELECT
      n.payload ->> 'lon',
      n.payload ->> 'lat',
      h.admin_level_id
    FROM house_numbers h
    JOIN osm_data.osm_nodes n ON n.id = h.node_id
  ";
  const SQL_NAMESAKES: &str = "
    SELECT
      namesake.id,
      namesake.wkb
    FROM admin_levels linked
    JOIN admin_levels namesake
      ON namesake.name = linked.name
      AND namesake.street_kind IS linked.street_kind
    WHERE linked.id = ?1
  ";
  const TIE_IN_DEGREES: f64 = 1e-9;

  let w = world();
  let (s, _) = linked(w, "house_number_nearest_namesake");
  let conn = s.ledger();
  let links: Vec<(Point, i64)> = conn
    .prepare(SQL_LINKS)
    .expect("failed to prepare the links")
    .query_map([], |r| Ok((Point::new(r.get(0)?, r.get(1)?), r.get(2)?)))
    .expect("failed to query the links")
    .map(|r| r.expect("failed to read a link"))
    .collect();
  let mut namesakes = conn
    .prepare(SQL_NAMESAKES)
    .expect("failed to prepare the namesakes");
  let mut chosen_among_several = 0;
  for (point, street) in links {
    let distances: Vec<(i64, f64)> = namesakes
      .query_map([street], |r| Ok((r.get(0)?, r.get::<_, Vec<u8>>(1)?)))
      .expect("failed to query the namesakes")
      .map(|r| r.expect("failed to read a namesake"))
      .map(|(id, wkb)| (id, Euclidean.distance(&point, &decode_wkb(&wkb))))
      .collect();
    let (_, own) = distances
      .iter()
      .find(|(id, _)| *id == street)
      .expect("a street is its own namesake");
    for (id, distance) in &distances {
      assert!(
        *own <= distance + TIE_IN_DEGREES,
        "the number at {point:?} is on {street}, and {id} is nearer"
      );
    }
    chosen_among_several += usize::from(distances.len() > 1);
  }
  assert!(chosen_among_several > 0, "{REGENERATE}");
}

// 00.12. a street mapped as `avenida` keeps the number whose node says `rua`, even with a `rua` of that
// name far away
#[test]
#[ignore]
fn _00_12_a_far_street_of_the_same_kind_does_not_take_a_number_from_the_near_one() {
  const AVENIDA: u8 = 1;
  const FAR_RUA: u64 = 128_152_679;

  let w = world();
  let s = streets(w, "house_number_far_street_of_the_kind");
  set_street_kind(&s.dir, WILLIAN_SPEERS, Some(AVENIDA));
  set_column(&s.dir, FAR_RUA, "name", "Willian Speers");
  house_numbers_at(w, &s.dir, &[]);

  assert_eq!(street_of(&s, NODE_OF_WILLIAN_SPEERS), way(WILLIAN_SPEERS));
}

// 01.00. the `#` prefix is a number only where the policy of the country allows it: the world
// relabelled as colombia reads it, the world itself, brazilian, does not
#[test]
#[ignore]
fn _01_00_the_hash_prefix_is_a_number_only_under_the_colombia_policy() {
  let w = world();
  let colombia = w.world_copy("house_number_hash_prefix");
  relabel_country(&colombia, Some("CO"));
  for number in ["#197", "# 197"] {
    let result = asked(w, &colombia, number);
    assert_eq!(
      first(&result)["house_number"],
      json!({
        "number": "197",
        "kind": "from_osm_data",
        "osm_node_ids": [NODE_OF_197],
        "meters_per_number": null,
      }),
      "{number}"
    );
    assert_eq!(levels_of(first(&result)).last(), Some(&12), "{number}");
  }
  let result = asked(w, &w.data_path, "#197");
  assert!(
    first(&result).get("house_number").is_none(),
    "brazil reads no number in '#197'"
  );
}

// 01.01. a compound number matches its stored value under colombia and is never presumed
#[test]
#[ignore]
fn _01_01_a_compound_number_is_read_only_where_the_policy_allows_it() {
  let w = world();
  let s = indexed(w, "house_number_compound");
  let point_of = |number: &str| {
    let wkb: Vec<u8> = s
      .ledger()
      .query_row(
        "SELECT wkb FROM house_numbers WHERE admin_level_id = ?1 AND number = ?2",
        rusqlite::params![NUMBERED_STREET_ID, number],
        |r| r.get(0),
      )
      .unwrap_or_else(|e| panic!("no {number} on the street: {e}; {REGENERATE}"));
    let Geometry::Point(point) = decode_wkb(&wkb) else {
      panic!("a house number is a point");
    };
    point
  };
  append(
    &s.dir.join("br/data.sqlite3"),
    &[
      synthetic {
        node_id: FIRST_INJECTED_NODE as u64,
        admin_level_id: NUMBERED_STREET_ID,
        number: "82-52",
        point: point_of("197"),
      },
      synthetic {
        node_id: FIRST_INJECTED_NODE as u64 + 1,
        admin_level_id: NUMBERED_STREET_ID,
        number: "82-60",
        point: point_of("232"),
      },
    ],
  );

  relabel_country(&s.dir, Some("CO"));
  let exact = asked(w, &s.dir, "82-52");
  assert_eq!(
    first(&exact)["house_number"],
    json!({
      "number": "82-52",
      "kind": "from_osm_data",
      "osm_node_ids": [FIRST_INJECTED_NODE],
      "meters_per_number": null,
    })
  );
  let known = asked(w, &s.dir, "197");
  assert_eq!(
    (&first(&exact)["latitude"], &first(&exact)["longitude"]),
    (&first(&known)["latitude"], &first(&known)["longitude"]),
    "the compound number sits on the point it was copied from"
  );
  let unplaced = asked(w, &s.dir, "82-56");
  assert!(
    first(&unplaced).get("house_number").is_none(),
    "a compound number is never presumed: the street answers bare"
  );
  assert_eq!(
    first(&asked(w, &s.dir, "82"))["house_number"]["kind"],
    "presumed_from_multiple_references_from_street",
    "the control: a simple number is presumed from the references of this street"
  );
  relabel_country(&s.dir, Some("BR"));
  assert!(
    first(&asked(w, &s.dir, "82-52"))
      .get("house_number")
      .is_none(),
    "brazil reads no number in '82-52'"
  );
}

// 01.02. the stage keeps, drops and canonizes the shapes the fixture never brings, as the policy
// of the country of the street says: brazil drops its non-values, a street without a country
// keeps them
#[test]
#[ignore]
fn _01_02_the_stage_keeps_drops_and_canonizes_the_shapes_the_fixture_never_brings() {
  type shape = (&'static str, Option<&'static str>, Option<&'static str>);
  const SHAPES: [shape; 20] = [
    ("  100  ", Some("100"), Some("100")),
    ("12 a", Some("12A"), Some("12A")),
    ("12-a", Some("12A"), Some("12A")),
    ("12a", Some("12A"), Some("12A")),
    ("12A", Some("12A"), Some("12A")),
    ("12-14", Some("12-14"), Some("12-14")),
    ("Lote 5", Some("Lote 5"), Some("Lote 5")),
    ("82-52", Some("82-52"), Some("82-52")),
    ("25B-48", Some("25B-48"), Some("25B-48")),
    ("16i56", Some("16i56"), Some("16i56")),
    ("", None, None),
    ("   ", None, None),
    ("s/n", None, Some("s/n")),
    ("S/N", None, Some("S/N")),
    ("  s/n  ", None, Some("s/n")),
    ("Sn", None, Some("Sn")),
    ("s/nº", None, Some("s/nº")),
    ("s/no", None, Some("s/no")),
    ("s/n.", None, Some("s/n.")),
    ("s n", None, Some("s n")),
  ];
  let stored = |under: fn(&shape) -> Option<&'static str>| {
    SHAPES
      .iter()
      .enumerate()
      .filter_map(|(offset, shape)| {
        under(shape).map(|number| (FIRST_INJECTED_NODE + offset as i64, number.to_string()))
      })
      .collect::<Vec<(i64, String)>>()
  };

  let w = world();
  let raws: Vec<&str> = SHAPES.iter().map(|shape| shape.0).collect();
  let (s, out) = injected(w, "house_number_shapes", &raws);
  let under_brazil = stored(|shape| shape.1);
  assert!(
    extracted_line(&out.stdout, HOUSE_NUMBERS + under_brazil.len() as i64),
    "stdout: {}",
    out.stdout
  );
  assert_eq!(
    injected_numbers(&s.ledger(), SHAPES.len()),
    under_brazil,
    "under brazil"
  );

  relabel_country(&s.dir, None);
  let out = stage(
    w,
    &s.dir,
    &["exec", "extract-osm-house-numbers", "--recreate"],
  );
  let under_default = stored(|shape| shape.2);
  assert!(
    extracted_line(&out.stdout, HOUSE_NUMBERS + under_default.len() as i64),
    "stdout: {}",
    out.stdout
  );
  assert_eq!(
    injected_numbers(&s.ledger(), SHAPES.len()),
    under_default,
    "under the default preset, which drops no value"
  );
}

// 01.03. a compound number matches its stored value whatever the case of its letter and whether
// its parts are hyphenated, and only where the policy reads compounds
#[test]
#[ignore]
fn _01_03_a_compound_number_matches_across_its_letter_case_and_separator() {
  let w = world();
  let (s, _) = injected(w, "house_number_compound_keys", &["25B-48", "16i56"]);
  for index in ["admin-levels-hierarchy", "addresses"] {
    index_at(w, &s.dir, index);
  }

  relabel_country(&s.dir, Some("CO"));
  for (typed, node) in [
    ("25b-48", FIRST_INJECTED_NODE),
    ("16I56", FIRST_INJECTED_NODE + 1),
    ("16i-56", FIRST_INJECTED_NODE + 1),
  ] {
    let result = asked(w, &s.dir, typed);
    assert_eq!(
      first(&result)["house_number"],
      json!({
        "number": typed,
        "kind": "from_osm_data",
        "osm_node_ids": [node],
        "meters_per_number": null,
      }),
      "{typed}"
    );
    assert_eq!(levels_of(first(&result)).last(), Some(&12), "{typed}");
  }
  relabel_country(&s.dir, Some("BR"));
  assert!(
    first(&asked(w, &s.dir, "16I56"))
      .get("house_number")
      .is_none(),
    "brazil reads no number in '16I56'"
  );
}

// 01.05. of the streets of one text, the one that stores the number typed answers first, then the
// one whose numbers place it, then the ones that only count metres
#[test]
#[ignore]
fn _01_05_the_street_that_knows_the_number_typed_answers_before_its_namesakes() {
  const NAMESAKES: &str = "rua castro alves";
  let [bare, stored] = APART_WAYS;
  let referenced = LOWER_WAY;
  let w = world();
  let s = resolved(w, "house_number_namesakes");
  indexed_and_merged(w, &s.dir);
  append(
    &s.dir.join("br/data.sqlite3"),
    &[synthetic {
      node_id: FIRST_INJECTED_NODE as u64,
      admin_level_id: way(stored),
      number: "10",
      point: Point::new(INJECTED_POINT.1, INJECTED_POINT.0),
    }],
  );
  let ranked = |text: &str| -> Vec<u64> {
    matches(&query_at(w, &s.dir, text))
      .iter()
      .filter_map(street_way)
      .filter(|osm_id| [bare, stored, referenced].contains(osm_id))
      .collect()
  };

  assert_eq!(
    ranked(NAMESAKES),
    [bare, referenced, stored],
    "without a number the ids decide; {REGENERATE}"
  );
  assert_eq!(
    ranked(&format!("{NAMESAKES} 10")),
    [stored, referenced, bare]
  );
}

// 01.06. a number also outweighs a slightly better text: without one the streets of the state come
// before the one of santos, and with one the only street whose numbers place it comes first
#[test]
#[ignore]
fn _01_06_the_street_that_places_the_number_answers_before_a_slightly_better_text() {
  const NAMESAKES: &str = "rua castro alves";
  const STATE: &str = "são paulo";

  let referenced = LOWER_WAY;
  let w = world();
  let ranked = |text: &str| -> Vec<u64> {
    matches(&query_at(w, &w.data_path, text))
      .iter()
      .filter_map(street_way)
      .filter(|osm_id| APART_WAYS.contains(osm_id) || *osm_id == referenced)
      .collect()
  };

  assert_eq!(
    ranked(&format!("{NAMESAKES}, {STATE}")).last(),
    Some(&referenced),
    "{REGENERATE}"
  );
  assert_eq!(
    ranked(&format!("{NAMESAKES} 10, {STATE}")).first(),
    Some(&referenced)
  );
}
