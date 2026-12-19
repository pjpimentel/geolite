use crate::common::ask::ask;
use crate::common::harness::{get, scenario, server, world, world_cell};
use crate::common::query::{matches, point_of};
use geo::{Distance, Haversine, Point};
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::Path;

macro_rules! countries {
  ($($iso:ident),* $(,)?) => {
    static COUNTRIES: [country; [$(stringify!($iso)),*].len()] = [$(country {
      iso: stringify!($iso),
      scenario: scenario {
        region: "02_countries",
        fixture_dir: concat!("02_countries/", stringify!($iso)),
        pbf: concat!(stringify!($iso), ".osm.pbf"),
      },
      world: world_cell::new(),
      parameters: include_str!(concat!(stringify!($iso), "/geocode-parameters.csv")),
    }),*];

    $(mod $iso {
      use super::{ADDRESS, REFERENCE_POINT, assert_every_parameter, country_of};

      #[test]
      #[ignore]
      fn _00_00_every_address_answers_its_friendly_name_near_the_reference_point() {
        assert_every_parameter(country_of(stringify!($iso)), &ADDRESS);
      }

      #[test]
      #[ignore]
      fn _00_01_every_reference_point_answers_the_street_of_its_address() {
        assert_every_parameter(country_of(stringify!($iso)), &REFERENCE_POINT);
      }
    })*
  };
}

countries!(ar, bo, br, cl, co, ec, gf, gy, pe, py, sr, uy, ve);

pub(crate) struct country {
  iso: &'static str,
  scenario: scenario,
  world: world_cell,
  parameters: &'static str,
}

pub(crate) fn country_of(iso: &str) -> &'static country {
  COUNTRIES
    .iter()
    .find(|country| country.iso == iso)
    .unwrap_or_else(|| panic!("{iso} is not in `countries!`"))
}

impl country {
  pub(crate) fn world(&'static self) -> &'static world {
    self.world.get(&self.scenario)
  }

  fn file(&self) -> String {
    format!("{}/geocode-parameters.csv", self.iso)
  }

  fn parameters(&self) -> Vec<(u64, parameter)> {
    let file = self.file();
    let mut reader = csv::Reader::from_reader(self.parameters.as_bytes());
    let headers = reader
      .headers()
      .unwrap_or_else(|e| panic!("the header of {file}: {e}"))
      .clone();
    reader
      .records()
      .map(|record| {
        let record = record.unwrap_or_else(|e| panic!("{file}: {e}"));
        let line = record.position().expect("a row read has a line").line();
        let row = record
          .deserialize(Some(&headers))
          .unwrap_or_else(|e| panic!("{file}:{line}: {e}"));
        (line, row)
      })
      .collect()
  }
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq)]
enum miss {
  compound_number,
  far_from_the_point,
  not_covered,
  wrong_area,
  wrong_city,
  wrong_number,
  wrong_street,
}

#[derive(Deserialize)]
struct parameter {
  input_query: String,
  expected_first_friendly_name: String,
  expected_first_coordinates: String,
  coordinates_tolerance_radius_in_meters: f64,
  known_miss: Option<miss>,
  known_reverse_miss: Option<miss>,
}

impl parameter {
  fn point(&self) -> Point<f64> {
    let (latitude, longitude) = self
      .expected_first_coordinates
      .split_once(',')
      .and_then(|(latitude, longitude)| Some((latitude.parse().ok()?, longitude.parse().ok()?)))
      .unwrap_or_else(|| panic!("{:?} has no `latitude,longitude`", self.input_query));
    Point::new(longitude, latitude)
  }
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

fn distance_to_the_reference(m: &Value, expected: &parameter) -> f64 {
  let (latitude, longitude) = point_of(m);
  Haversine.distance(Point::new(longitude, latitude), expected.point())
}

fn friendly_name_of(m: &Value) -> &str {
  m["friendly_name"].as_str().unwrap_or_default()
}

fn street_of(friendly_name: &str) -> &str {
  friendly_name.split(',').next().unwrap_or_default()
}

fn check_coordinates_of_the_address(expected: &parameter, answer: &Value) -> Result<(), String> {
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

fn check_street_of_the_coordinates(expected: &parameter, answer: &Value) -> Result<(), String> {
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
  input: fn(&parameter) -> &str,
  known_miss: fn(&parameter) -> Option<miss>,
  check: fn(&parameter, &Value) -> Result<(), String>,
}

const ADDRESS: direction = direction {
  input: |p| &p.input_query,
  known_miss: |p| p.known_miss,
  check: check_coordinates_of_the_address,
};

const REFERENCE_POINT: direction = direction {
  input: |p| &p.expected_first_coordinates,
  known_miss: |p| p.known_reverse_miss,
  check: check_street_of_the_coordinates,
};

fn assert_every_parameter(country: &'static country, direction: &direction) {
  let file = country.file();
  let parameters = country.parameters();
  let w = country.world();
  assert_eq!(
    w.build_status, 0,
    "the build of {} failed: {}",
    country.scenario.pbf, w.build_stderr
  );
  let s = w.start_server();

  let mut right = 0;
  let mut known_misses = 0;
  let mut surprises: Vec<String> = Vec::new();
  for (line, expected) in &parameters {
    let input = (direction.input)(expected);
    let row = format!("{file}:{line} {input:?}");
    let known_miss = (direction.known_miss)(expected);
    if known_miss == Some(miss::not_covered) {
      known_misses += 1;
      println!("{row} ... not covered by the map");
      continue;
    }
    let answer = answer_of(w, &s, input).unwrap_or_else(|e| panic!("{row} {e}"));
    match ((direction.check)(expected, &answer), known_miss) {
      (Ok(()), None) => {
        right += 1;
        println!("{row} ... ok");
      }
      (Err(_), Some(cause)) => {
        known_misses += 1;
        println!("{row} ... known miss, {cause:?}");
      }
      (Err(missed), None) => {
        println!("{row} ... FAILED");
        surprises.push(format!("{row} {missed}"));
      }
      (Ok(()), Some(cause)) => {
        println!("{row} ... FAILED");
        surprises.push(format!(
          "{row} is right now, so clear its known miss, {cause:?}"
        ));
      }
    }
  }

  let summary = format!(
    "{file}: {right} of {} right, {known_misses} known misses, {} surprises",
    parameters.len(),
    surprises.len()
  );
  println!("{summary}");
  assert!(
    surprises.is_empty(),
    "{summary}\n  {}",
    surprises.join("\n  ")
  );
}

#[test]
#[ignore]
fn _00_02_every_country_folder_is_in_the_list() {
  let folders: BTreeSet<String> =
    std::fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/02_countries"))
      .expect("the folder of the countries")
      .map(|entry| entry.expect("an entry of the folder"))
      .filter(|entry| entry.path().is_dir())
      .map(|entry| entry.file_name().to_string_lossy().into_owned())
      .collect();
  let listed: BTreeSet<String> = COUNTRIES.iter().map(|c| c.iso.to_string()).collect();
  assert_eq!(
    folders, listed,
    "every folder of a country goes in `countries!`"
  );
}
