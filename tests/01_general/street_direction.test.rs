use crate::admin_level::admin_levels_at;
use crate::common::harness::{encode, get, world};
use crate::common::query::{first, id_of, matches, name_at, point_of};
use crate::extract::{REGENERATE, count, extracted};
use crate::general::world;
use crate::street_merge::{LOWER_WAY, UPPER_WAY, indexed_and_merged, lines_of, resolved, way};
use rusqlite::OptionalExtension;

const NORTH: u8 = 0;
const SOUTH: u8 = 2;
const TWO_WAY_AVENUE: &str = "avenida conselheiro nebias, boqueirao, santos";
const NORTHBOUND: &str = "Avenida Conselheiro Nébias (sentido norte)";
const SOUTHBOUND: &str = "Avenida Conselheiro Nébias (sentido sul)";
const POINT_ON_THE_AVENUE: &str = "-23.96649,-46.32365";

struct direction {
  two_way: bool,
  street_id: Option<i64>,
  heading: Option<u8>,
  part: Option<u16>,
}

fn direction_of(conn: &rusqlite::Connection, osm_id: u64) -> direction {
  conn
    .query_row(
      "SELECT two_way, street_id, heading, part FROM admin_levels WHERE id = ?1",
      [way(osm_id)],
      |r| {
        Ok(direction {
          two_way: r.get(0)?,
          street_id: r.get(1)?,
          heading: r.get(2)?,
          part: r.get(3)?,
        })
      },
    )
    .optional()
    .expect("failed to read a street")
    .unwrap_or_else(|| panic!("way {osm_id} has no row; {REGENERATE}"))
}

fn streets_answered(w: &world, query: &str) -> Vec<String> {
  matches(&w.run(&[query]))
    .iter()
    .filter_map(|m| name_at(m, 12))
    .collect()
}

// 00.00. the two carriageways of an avenue are two rows of one street, each with its direction
#[test]
#[ignore]
fn _00_00_the_carriageways_of_an_avenue_are_rows_under_one_street_id() {
  const SQL_HEADINGS: &str = "
    SELECT
      heading
    FROM admin_levels
    WHERE name = 'Conselheiro Nébias'
    AND heading IS NOT NULL
    AND street_id = (
      SELECT
        street_id
      FROM admin_levels
      WHERE name = 'Conselheiro Nébias'
      AND heading = 0
      LIMIT 1
    )
    ORDER BY heading
  ";

  let conn = world().open_sqlite();
  let headings: Vec<u8> = conn
    .prepare(SQL_HEADINGS)
    .expect("failed to prepare the headings")
    .query_map([], |r| r.get(0))
    .expect("failed to query the headings")
    .map(|r| r.expect("failed to read a heading"))
    .collect();
  assert!(headings.contains(&NORTH), "{headings:?}; {REGENERATE}");
  assert!(headings.contains(&SOUTH), "{headings:?}; {REGENERATE}");
}

// 00.01. a street that is one row has nothing to be told apart from
#[test]
#[ignore]
fn _00_01_a_street_of_one_row_has_no_street_id() {
  let conn = world().open_sqlite();
  assert_eq!(
    count(
      &conn,
      "SELECT COUNT(*) FROM (SELECT street_id FROM admin_levels WHERE street_id IS NOT NULL \
       GROUP BY street_id HAVING COUNT(*) < 2)"
    ),
    0
  );
  assert_eq!(
    count(
      &conn,
      "SELECT COUNT(*) FROM admin_levels WHERE street_id IS NULL \
       AND (heading IS NOT NULL OR part IS NOT NULL)"
    ),
    0
  );
}

// 00.02. no two rows of one street are shown under the same name
#[test]
#[ignore]
fn _00_02_the_rows_of_a_street_are_never_told_by_the_same_suffix() {
  let conn = world().open_sqlite();
  assert_eq!(
    count(
      &conn,
      "SELECT COUNT(*) FROM (SELECT 1 FROM admin_levels WHERE street_id IS NOT NULL \
       GROUP BY street_id, heading, part HAVING COUNT(*) > 1)"
    ),
    0
  );
}

// 00.03. a way tagged `oneway=-1` is driven against its points, so they are kept reversed
#[test]
#[ignore]
fn _00_03_a_way_driven_against_its_points_is_kept_reversed() {
  let w = world();
  let s = extracted(w, "street_direction_reversed", "2", &[]);
  let folded = lines_of(&w.open_sqlite(), way(LOWER_WAY));
  let changed = rusqlite::Connection::open(s.dir.join("osm_data.sqlite3"))
    .expect("failed to open the osm data")
    .execute(
      "UPDATE osm_ways SET payload = JSONB_SET(payload, '$.tags.oneway', '-1') WHERE id = ?1",
      [UPPER_WAY as i64],
    )
    .expect("failed to tag the way");
  assert_eq!(changed, 1, "{REGENERATE}");

  admin_levels_at(w, &s.dir, "2,4,8,10,12", &[]);

  let conn = s.ledger();
  let mut reversed = folded.last().expect("the street has a line").clone();
  reversed.0.reverse();
  assert_eq!(lines_of(&conn, way(UPPER_WAY)), vec![reversed]);
  assert!(!direction_of(&conn, UPPER_WAY).two_way);
}

// 00.04. a street driven one way that goes on both ways has no carriageway to be told apart from, so
// it is one row with no direction
#[test]
#[ignore]
fn _00_04_a_one_way_stretch_that_goes_on_both_ways_is_one_row_without_a_direction() {
  let w = world();
  let s = resolved(w, "street_direction_one_carriageway");
  let apart = s.ledger();
  assert!(direction_of(&apart, LOWER_WAY).two_way, "{REGENERATE}");
  assert!(!direction_of(&apart, UPPER_WAY).two_way, "{REGENERATE}");
  drop(apart);

  indexed_and_merged(w, &s.dir);

  let conn = s.ledger();
  let street = direction_of(&conn, LOWER_WAY);
  assert_eq!(street.street_id, None);
  assert_eq!(street.heading, None);
  assert_eq!(street.part, None);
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

// 01.00. contract: a text answers the street once per direction, each under its own name
#[test]
#[ignore]
fn _01_00_a_text_answers_a_street_once_per_direction() {
  assert_eq!(
    streets_answered(world(), TWO_WAY_AVENUE),
    [NORTHBOUND, SOUTHBOUND],
    "{REGENERATE}"
  );
}

// 01.01. contract: the name answered, sent back as the query, finds the same street and number
#[test]
#[ignore]
fn _01_01_the_suffix_of_an_answer_is_not_read_as_part_of_the_query() {
  let w = world();
  let asked = w.run(&["avenida conselheiro nebias 700, boqueirao, santos"]);
  for suffix in [
    "(sentido norte)",
    "(sentido sul, parte 2)",
    "(parte 3)",
    "(northbound, part 1)",
  ] {
    let echoed = w.run(&[&format!(
      "avenida conselheiro nebias {suffix} 700, boqueirao, santos"
    )]);
    assert_eq!(matches(&echoed), matches(&asked), "{suffix}");
  }
}

// 01.02. contract: a point answers the nearest row of a street and not its other directions
#[test]
#[ignore]
fn _01_02_a_point_answers_each_street_once() {
  let streets = streets_answered(world(), POINT_ON_THE_AVENUE);
  let avenue: Vec<&String> = streets
    .iter()
    .filter(|name| [NORTHBOUND, SOUTHBOUND].contains(&name.as_str()))
    .collect();
  assert_eq!(avenue, [NORTHBOUND], "{streets:?}; {REGENERATE}");
}

// 01.03. contract: the record of each direction is the match of that direction
#[test]
#[ignore]
fn _01_03_the_record_of_a_direction_is_its_match() {
  let w = world();
  let s = w.start_server();
  let result = w.run(&["avenida conselheiro nebias 700, boqueirao, santos"]);
  assert_eq!(matches(&result).len(), 2, "{REGENERATE}");
  for m in matches(&result) {
    let record = get(s.port, &format!("/address?id={}", encode(id_of(m)))).json();
    assert_eq!(record["friendly_name"], m["friendly_name"]);
    assert_eq!(point_of(&record), point_of(m));
  }
}

// 01.04. a street without a second carriageway answers once, with no direction in its name
#[test]
#[ignore]
fn _01_04_a_street_of_one_carriageway_answers_once_without_a_direction() {
  assert_eq!(
    streets_answered(world(), "rua castro alves 35, embare, santos, sao paulo"),
    ["Rua Castro Alves"],
    "{REGENERATE}"
  );
}

// 01.05. the directions of a street share its known numbers: the one that holds the number answers
// first, and the other one answers beside it
#[test]
#[ignore]
fn _01_05_the_direction_that_holds_the_number_answers_first() {
  let result = world().run(&["avenida washington luiz 565, boqueirao, santos"]);
  let top = first(&result);
  assert_eq!(
    name_at(top, 12).as_deref(),
    Some("Avenida Washington Luiz (sentido norte)")
  );
  assert_eq!(top["house_number"]["kind"], "from_osm_data", "{REGENERATE}");
  assert_eq!(
    name_at(&matches(&result)[1], 12).as_deref(),
    Some("Avenida Washington Luiz (sentido sul)")
  );
}

// 01.06. contract: a direction kept in more than one row is named by the direction alone
#[test]
#[ignore]
fn _01_06_the_name_of_a_direction_does_not_number_its_rows() {
  const SQL_ROWS_OF_ONE_DIRECTION: &str = "
    SELECT COUNT(*)
    FROM admin_levels
    WHERE name = 'da Constituição'
      AND part IS NOT NULL
  ";

  let w = world();
  assert!(
    count(&w.open_sqlite(), SQL_ROWS_OF_ONE_DIRECTION) > 1,
    "{REGENERATE}"
  );
  assert_eq!(
    streets_answered(w, "rua da constituicao, vila nova, santos"),
    [
      "Rua da Constituição (sentido sul)",
      "Rua da Constituição (sentido norte)"
    ],
    "{REGENERATE}"
  );
}
