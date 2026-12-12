use crate::base::world_of;
use crate::common::ask::ask;
use crate::common::harness::{get, server, world};
use crate::common::query::{matches, point_of};
use geo::{Distance, Haversine, Point};
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(Deserialize)]
struct quality_parameter {
  input_pbf_file: String,
  skip_test: Option<u32>,
  skip_reverse_test: Option<u32>,
  input_query: String,
  expected_first_friendly_name: String,
  expected_first_coordinates: String,
  coordinates_tolerance_radius_in_meters: f64,
}

impl quality_parameter {
  fn point(&self) -> Point<f64> {
    let (latitude, longitude) = self
      .expected_first_coordinates
      .split_once(',')
      .and_then(|(latitude, longitude)| Some((latitude.parse().ok()?, longitude.parse().ok()?)))
      .unwrap_or_else(|| panic!("{:?} has no `latitude,longitude`", self.input_query));
    Point::new(longitude, latitude)
  }
}

fn quality_parameters_by_pbf() -> BTreeMap<String, Vec<(u64, quality_parameter)>> {
  let mut reader = csv::Reader::from_reader(include_str!("quality_parameters.csv").as_bytes());
  let headers = reader
    .headers()
    .expect("the header of quality_parameters.csv")
    .clone();
  let mut by_pbf: BTreeMap<String, Vec<(u64, quality_parameter)>> = BTreeMap::new();
  for record in reader.records() {
    let record = record.expect("a row of quality_parameters.csv");
    let line = record.position().expect("a row read has a line").line();
    let row: quality_parameter = record
      .deserialize(Some(&headers))
      .unwrap_or_else(|e| panic!("quality_parameters.csv:{line}: {e}"));
    by_pbf
      .entry(row.input_pbf_file.clone())
      .or_default()
      .push((line, row));
  }
  by_pbf
}

fn answer_of(w: &world, s: &server, query: &str) -> Result<Value, String> {
  let ask = ask(query);
  let args = ask.cli_args();
  let cli = w.geolite(&args.iter().map(String::as_str).collect::<Vec<_>>());
  if cli.status != 0 {
    return Err(format!("exited {} on the cli: {}", cli.status, cli.stderr));
  }
  let http = get(s.port, &ask.http_path());
  if http.status != 200 {
    return Err(format!(
      "returned {} on the http api: {}",
      http.status,
      http.text()
    ));
  }
  let from_cli: Value = serde_json::from_str(&cli.stdout)
    .map_err(|e| format!("printed invalid json on the cli: {e}"))?;
  if from_cli != http.json() {
    return Err("answered differently on the cli and on the http api".to_string());
  }
  Ok(from_cli)
}

fn distance_to_the_reference(m: &Value, expected: &quality_parameter) -> f64 {
  let (latitude, longitude) = point_of(m);
  Haversine.distance(Point::new(longitude, latitude), expected.point())
}

fn friendly_name_of(m: &Value) -> &str {
  m["friendly_name"].as_str().unwrap_or_default()
}

fn street_of(friendly_name: &str) -> &str {
  friendly_name.split(',').next().unwrap_or_default()
}

fn check_coordinates_of_the_address(
  expected: &quality_parameter,
  answer: &Value,
) -> Result<(), String> {
  let top = matches(answer).first().ok_or("answered nothing")?;
  let friendly_name = friendly_name_of(top);
  let off = distance_to_the_reference(top, expected);
  let named_as_expected = friendly_name == expected.expected_first_friendly_name;
  let near_the_reference = off <= expected.coordinates_tolerance_radius_in_meters;
  if named_as_expected && near_the_reference {
    return Ok(());
  }
  Err(format!(
    "answered {friendly_name:?}, {off:.0} m from the reference point"
  ))
}

fn check_street_of_the_coordinates(
  expected: &quality_parameter,
  answer: &Value,
) -> Result<(), String> {
  let street = street_of(&expected.expected_first_friendly_name);
  let answered = matches(answer).iter().any(|m| {
    street_of(friendly_name_of(m)) == street
      && distance_to_the_reference(m, expected) <= expected.coordinates_tolerance_radius_in_meters
  });
  if answered {
    return Ok(());
  }
  let names: Vec<&str> = matches(answer).iter().map(friendly_name_of).collect();
  Err(format!("answered no {street:?}, but {names:?}"))
}

struct direction {
  input: fn(&quality_parameter) -> &str,
  skip: fn(&quality_parameter) -> Option<u32>,
  check: fn(&quality_parameter, &Value) -> Result<(), String>,
}

fn assert_every_quality_parameter(direction: direction) {
  for (pbf, quality_parameters) in quality_parameters_by_pbf() {
    let w = world_of(&pbf);
    assert_eq!(
      w.build_status, 0,
      "the build of {pbf} failed: {}",
      w.build_stderr
    );
    let s = w.start_server();

    let mut misses: Vec<String> = Vec::new();
    println!("\n{pbf}: {} quality parameters", quality_parameters.len());
    for (line, expected) in &quality_parameters {
      let input = (direction.input)(expected);
      let row = format!("quality_parameters.csv:{line} {input:?}");
      if (direction.skip)(expected).unwrap_or(0) > 0 {
        println!("{row} ... skipped");
        continue;
      }
      match answer_of(w, &s, input).and_then(|answer| (direction.check)(expected, &answer)) {
        Ok(()) => println!("{row} ... ok"),
        Err(miss) => {
          println!("{row} ... FAILED");
          misses.push(format!("{row} {miss}"));
        }
      }
    }

    assert!(
      misses.is_empty(),
      "{} of {} quality parameters of {pbf} missed:\n  {}",
      misses.len(),
      quality_parameters.len(),
      misses.join("\n  ")
    );
  }
}

// 00.00. result quality
#[test]
#[ignore]
fn _00_00_every_quality_parameter_answers_its_friendly_name_near_the_reference_point() {
  assert_every_quality_parameter(direction {
    input: |p| &p.input_query,
    skip: |p| p.skip_test,
    check: check_coordinates_of_the_address,
  });
}

// 00.01. result quality: the reference point sits on the building, so the street nearest to it can
// be another one and the number differs; the street of the address must be among the answers
#[test]
#[ignore]
fn _00_01_every_reference_point_answers_the_street_of_its_quality_parameter() {
  assert_every_quality_parameter(direction {
    input: |p| &p.expected_first_coordinates,
    skip: |p| p.skip_reverse_test,
    check: check_street_of_the_coordinates,
  });
}
