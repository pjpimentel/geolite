use crate::common::harness::{encode, get, get_with, record_of};
use crate::common::query::{first, id_of, level_at, levels_of, matches, name_at, wkt_at};
use crate::general::world;
use crate::street_merge::EUCLIDES_GONZAGA_QUERY;
use geo::Geometry;
use geozero::{ToGeo, wkt::Wkt};
use serde_json::{Value, json};

const AVENUE_QUERY: &str = "avenida monteiro lobato, sao paulo 11380-500";
const ANY_TEXT: &str = "rua castro alves";
const NUMBERED_TEXT: &str = "rua castro alves 35";
const ANY_POINT: &str = "-23.970949,-46.318730";
const NUMBERED_POINT: &str = "-23.98202,-46.31005";
// the square is 69 m long and carries no number: 300 is past its end
const PAST_THE_SQUARE_TEXT: &str = "praca doutor hipolito do rego 300, embare, santos";
const SQUARE: &str = "Praça Doutor Hipólito do Rego";

// the levels of a match or of a record as a client reads them, in one order whatever the service
fn ladder_of(m: &Value) -> Vec<Value> {
  let mut levels: Vec<Value> = m["admin_levels"]
    .as_array()
    .expect("admin_levels must be an array")
    .iter()
    .map(|level| {
      json!({
        "level": level["level"],
        "name": level["name"],
        "post_code": level["post_code"],
        "osm_relation_id": level["osm_relation_id"],
        "osm_way_id": level["osm_way_id"],
        "osm_merged_way_ids": level["osm_merged_way_ids"],
      })
    })
    .collect();
  levels.sort_by_key(Value::to_string);
  levels
}

fn text_answer(port: u16) -> Value {
  get(port, &format!("/geocode?query={}", encode(ANY_TEXT))).json()
}

fn numbered_answer(port: u16) -> Value {
  get(port, &format!("/geocode?query={}", encode(NUMBERED_TEXT))).json()
}

fn point_answer(port: u16) -> Value {
  get(port, &format!("/geocode?query={}", encode(ANY_POINT))).json()
}

fn path_of(id: &str) -> String {
  format!("/address?id={}", encode(id))
}

// 00.00. contract: the record of a text match is the match again, every level with its shape and
// nothing of the question
#[test]
#[ignore]
fn _00_00_the_record_of_a_text_match_carries_the_shape_of_every_level() {
  let s = world().start_server();
  let answer = text_answer(s.port);
  let top = first(&answer);
  let record = record_of(s.port, top);
  assert_eq!(record["id"], top["id"]);
  assert_eq!(ladder_of(&record), ladder_of(top));
  assert_eq!(record["attributes"], top["attributes"]);
  for level in record["admin_levels"]
    .as_array()
    .expect("admin_levels must be an array")
  {
    assert!(
      level["wkt"].is_string(),
      "every level of a record has its shape: {level}"
    );
  }
  for level in top["admin_levels"]
    .as_array()
    .expect("admin_levels must be an array")
  {
    assert!(
      level.get("wkt").is_none(),
      "no level of a match has one: {level}"
    );
  }
  assert!(record.get("house_number").is_none());
  assert!(record["similarity"].is_null());
  assert!(record["score"].is_null());
  assert!(record["coordinates_distance_in_meters"].is_null());
}

// 00.01. contract: the record of a coordinate match is the same ladder under the same id, with
// the number the point answered placed on the street again: on the number's own point, where the
// match answered the point of the street closest to the question
#[test]
#[ignore]
fn _00_01_the_record_of_a_coordinate_match_places_its_number_again() {
  let s = world().start_server();
  let answer = point_answer(s.port);
  let top = first(&answer);
  assert!(
    top["house_number"].is_object(),
    "a point answers a number: {top}"
  );
  let record = record_of(s.port, top);
  assert_eq!(record["id"], top["id"]);
  assert_eq!(ladder_of(&record), ladder_of(top));
  assert_eq!(record["house_number"], top["house_number"]);
  assert_eq!(record["friendly_name"], top["friendly_name"]);
  assert!(record["coordinates_distance_in_meters"].is_null());
  for axis in ["latitude", "longitude"] {
    let apart = (record[axis].as_f64().unwrap() - top[axis].as_f64().unwrap()).abs();
    assert!(
      apart < 0.001,
      "{axis}: the number's own point sits on the same street, {apart} degrees from the closest point the match answered"
    );
  }
  for level in record["admin_levels"]
    .as_array()
    .expect("admin_levels must be an array")
  {
    assert!(level["wkt"].is_string(), "{level}");
  }
}

// 00.02. contract: every id an answer gives is found again
#[test]
#[ignore]
fn _00_02_every_id_of_an_answer_is_found_again() {
  let s = world().start_server();
  let answer = point_answer(s.port);
  assert_eq!(matches(&answer).len(), 10);
  for m in matches(&answer) {
    assert_eq!(record_of(s.port, m)["id"], m["id"]);
  }
}

// 00.03. contract: an id spells a path the hierarchy must know; the elements out of order, the
// root dropped or a number on a country is no address, and case does not matter
#[test]
#[ignore]
fn _00_03_a_forged_path_is_not_found_and_case_does_not_matter() {
  let s = world().start_server();
  let answer = text_answer(s.port);
  let id = id_of(first(&answer));
  let segments: Vec<&str> = id.split('.').collect();
  assert!(segments.len() >= 3, "a street under its country: {id}");
  let (iso, elements) = (segments[0], &segments[1..]);

  let mut reversed: Vec<&str> = elements.to_vec();
  reversed.reverse();
  let forged = [
    format!("{iso}.{}", reversed.join(".")),
    format!("{iso}.{}", elements[1..].join(".")),
    format!("{iso}.{}.{}", elements[0], elements.join(".")),
    format!("{iso}.{}.n10", elements[0]),
  ];
  for forged in &forged {
    let r = get(s.port, &path_of(forged));
    assert_eq!(r.status, 404, "{forged}: {}", r.text());
    assert_eq!(r.text(), r#"{"error":"address not found"}"#);
  }

  let upper = get(s.port, &path_of(&id.to_ascii_uppercase()));
  assert_eq!(upper.status, 200, "{}", upper.text());
  assert_eq!(
    upper.json()["id"],
    id,
    "the record spells its id in lowercase"
  );
}

// 00.04. etag: a record carries the etag of its id and the version, answers 304 to it before any
// shape is read, and the same whatever the case of the id
#[test]
#[ignore]
fn _00_04_a_record_carries_an_etag_of_its_id_and_answers_not_modified() {
  let s = world().start_server();
  let answer = point_answer(s.port);
  let ids: Vec<&str> = matches(&answer).iter().map(id_of).collect();
  let r = get(s.port, &path_of(ids[0]));
  assert_eq!(r.status, 200);
  let etag = r
    .header("etag")
    .expect("a record carries an etag")
    .to_string();

  let again = get_with(s.port, &path_of(ids[0]), &[("If-None-Match", &etag)]);
  assert_eq!(again.status, 304);
  assert!(again.body.is_empty(), "a 304 carries no body");
  assert_eq!(again.header("etag"), Some(etag.as_str()));

  let upper = get(s.port, &path_of(&ids[0].to_ascii_uppercase()));
  assert_eq!(
    upper.header("etag"),
    Some(etag.as_str()),
    "one etag whatever the case"
  );

  let other = get(s.port, &path_of(ids[1]));
  assert_eq!(other.status, 200);
  assert_ne!(
    other.header("etag"),
    Some(etag.as_str()),
    "another id, another etag"
  );
}

// 00.06. contract: a numbered text match names its number in the id, and its record places it on
// the same point under the same label
#[test]
#[ignore]
fn _00_06_the_record_of_a_numbered_text_match_carries_the_number() {
  let s = world().start_server();
  let answer = numbered_answer(s.port);
  let top = first(&answer);
  assert_eq!(top["house_number"]["number"], "35", "{top}");
  let id = id_of(top);
  assert!(id.ends_with(".n35"), "the number comes last: {id}");
  let bare = &id[..id.len() - ".n35".len()];
  let record = record_of(s.port, top);
  assert_eq!(record["id"], top["id"]);
  assert_eq!(record["house_number"], top["house_number"]);
  assert_eq!(record["latitude"], top["latitude"]);
  assert_eq!(record["longitude"], top["longitude"]);
  assert_eq!(record["friendly_name"], top["friendly_name"]);

  let street = get(s.port, &path_of(bare)).json();
  assert_eq!(street["id"], bare, "the same street without its number");
  assert!(street.get("house_number").is_none());
  assert_ne!(street["friendly_name"], top["friendly_name"]);
}

// 00.07. contract: a record asked under a number the street is too short for is the record of the
// number the street holds at that end, under that number's own id
#[test]
#[ignore]
fn _00_07_a_record_asked_under_a_number_the_street_is_too_short_for_answers_the_number_at_its_end()
{
  let s = world().start_server();
  let answer = get(
    s.port,
    &format!("/geocode?query={}", encode(PAST_THE_SQUARE_TEXT)),
  )
  .json();
  let top = first(&answer);
  assert_eq!(name_at(top, 12).as_deref(), Some(SQUARE), "{top}");
  let answered = top["house_number"]["number"]
    .as_str()
    .expect("the square answers a number");
  assert_ne!(answered, "300", "{top}");
  let id = id_of(top);
  let suffix = format!(".n{answered}");
  assert!(id.ends_with(&suffix), "the number comes last: {id}");
  let asked = format!("{}.n300", &id[..id.len() - suffix.len()]);

  let record = get(s.port, &path_of(&asked));
  assert_eq!(record.status, 200, "{}", record.text());
  let record = record.json();
  assert_eq!(
    record["id"], id,
    "the record is the one of the number answered"
  );
  assert_eq!(record["house_number"], top["house_number"]);
  assert_eq!(record["latitude"], top["latitude"]);
  assert_eq!(record["longitude"], top["longitude"]);
}

// 00.08. contract: the record of a text match carries the geometry of every level
#[test]
#[ignore]
fn _00_08_the_record_of_a_text_match_carries_the_geometry_of_every_level() {
  let w = world();
  let s = w.start_server();
  let result = w.query_json(&[EUCLIDES_GONZAGA_QUERY]);
  let top = record_of(s.port, first(&result));
  let wkt_of =
    |level: u64| wkt_at(&top, level).unwrap_or_else(|| panic!("level {level} must carry geometry"));
  assert!(
    wkt_of(12).starts_with("MULTILINESTRING"),
    "the ways of the street fold into a multi-line"
  );

  let country = wkt_of(2);
  assert!(
    country.starts_with("MULTIPOLYGON"),
    "a closed country ring is a multipolygon"
  );
  assert!(
    country.len() > 512 * 1024,
    "the brazil ring is hundreds of kilobytes; it is what makes the content-length contract testable"
  );
}

// 00.09. contract: the record of a coordinate match carries the same geometry per level
#[test]
#[ignore]
fn _00_09_the_record_of_a_coordinate_match_carries_the_geometry_of_every_level() {
  let w = world();
  let s = w.start_server();
  let result = w.query_json(&[NUMBERED_POINT, "--min-quality", "1"]);
  let top = record_of(s.port, first(&result));
  assert_eq!(levels_of(&top), [2, 4, 8, 10, 12]);
  assert!(
    wkt_at(&top, 12).is_some_and(|wkt| wkt.starts_with("LINESTRING")),
    "streets are always lines"
  );
  for level in [10, 8, 4, 2] {
    assert!(
      wkt_at(&top, level).is_some_and(|wkt| wkt.starts_with("MULTIPOLYGON")),
      "level {level} is an area"
    );
  }
}

// 00.10. contract: the wkt of a folded street and the ways it names describe each other: one line
// per way, the street's own way first
#[test]
#[ignore]
fn _00_10_the_wkt_of_a_folded_street_has_one_line_per_merged_way() {
  let w = world();
  let s = w.start_server();
  for (query, ways) in [(AVENUE_QUERY, 5), (EUCLIDES_GONZAGA_QUERY, 5)] {
    let result = w.query_json(&[query]);
    let street = level_at(first(&result), 12).expect("the top match is a street");
    let trace = street["osm_merged_way_ids"]
      .as_array()
      .unwrap_or_else(|| panic!("{query:?} answers a folded street"));
    assert_eq!(trace.len(), ways, "the fixture changed for {query:?}");
    assert_eq!(trace[0], street["osm_way_id"], "its own way comes first");
    let record = record_of(s.port, first(&result));
    let drawn = level_at(&record, 12).expect("the record keeps the street");
    let wkt = drawn["wkt"]
      .as_str()
      .expect("the record of the street carries its geometry");
    match Wkt(wkt)
      .to_geo()
      .expect("the street geometry must be valid wkt")
    {
      Geometry::MultiLineString(lines) => assert_eq!(lines.0.len(), trace.len()),
      other => panic!("{query:?} answers a street that is not a multi-line: {other:?}"),
    }
  }
}
