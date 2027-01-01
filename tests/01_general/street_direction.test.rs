use crate::admin_level::admin_levels_at;
use crate::common::harness::{encode, get, query_at, world};
use crate::common::query::{first, id_of, matches, name_at, point_of};
use crate::extract::{REGENERATE, count, extracted};
use crate::general::world;
use crate::street_merge::{LOWER_WAY, UPPER_WAY, indexed_and_merged, lines_of, resolved, way};
use rusqlite::OptionalExtension;

const NORTH: u8 = 0;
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

// 00.00. a stretch driven one way and a stretch driven both ways are two rows of one street
#[test]
#[ignore]
fn _00_00_a_street_keeps_one_row_per_direction_under_one_street_id() {
  let conn = world().open_sqlite();
  let (both_ways, one_way) = (
    direction_of(&conn, LOWER_WAY),
    direction_of(&conn, UPPER_WAY),
  );
  assert!(both_ways.two_way, "{REGENERATE}");
  assert!(!one_way.two_way, "{REGENERATE}");
  assert_eq!(both_ways.street_id, Some(way(LOWER_WAY)));
  assert_eq!(one_way.street_id, Some(way(LOWER_WAY)));
  assert_eq!(
    both_ways.heading, None,
    "no direction to tell on a two way row"
  );
  assert_eq!(one_way.heading, Some(NORTH), "{REGENERATE}");
  assert_eq!(one_way.part, None, "the only row that goes north");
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
  let drawn = lines_of(&w.open_sqlite(), way(UPPER_WAY));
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
  let mut reversed = drawn[0].clone();
  reversed.0.reverse();
  assert_eq!(lines_of(&conn, way(UPPER_WAY)), vec![reversed]);
  assert!(!direction_of(&conn, UPPER_WAY).two_way);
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

// 01.04. the directions of a street share its known numbers: the one that holds the number answers
// first, and the other one answers beside it
#[test]
#[ignore]
fn _01_04_the_direction_that_holds_the_number_answers_first() {
  let w = world();
  let s = resolved(w, "street_direction_numbers");
  indexed_and_merged(w, &s.dir);
  let result = query_at(w, &s.dir, "rua castro alves 35, embare, santos, sao paulo");
  let top = first(&result);
  assert_eq!(
    name_at(top, 12).as_deref(),
    Some("Rua Castro Alves (sentido norte)")
  );
  assert_eq!(top["house_number"]["kind"], "from_osm_data", "{REGENERATE}");
}
