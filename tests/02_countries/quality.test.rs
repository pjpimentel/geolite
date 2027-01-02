use crate::common::ask::ask;
use crate::common::harness::{get, scenario, server, world, world_cell};
use crate::common::query::{matches, name_at, number_of, point_of};
use geo::{Distance, Haversine, Point};
use serde::Deserialize;
use serde_json::Value;
use std::collections::BTreeSet;
use std::path::Path;

// `do` is a word of rust: its module takes another name
macro_rules! country_tests {
  (do) => {
    country_tests!(do_, "do");
  };
  ($iso:ident) => {
    country_tests!($iso, stringify!($iso));
  };
  ($module:ident, $iso:expr) => {
    mod $module {
      use super::{ADDRESS, REFERENCE_POINT, assert_every_parameter, country_of};

      #[test]
      #[ignore]
      fn _00_00_every_address_answers_its_friendly_name_near_the_reference_point() {
        assert_every_parameter(country_of($iso), &ADDRESS);
      }

      #[test]
      #[ignore]
      fn _00_01_every_reference_point_answers_the_street_of_its_address() {
        assert_every_parameter(country_of($iso), &REFERENCE_POINT);
      }
    }
  };
}

macro_rules! countries {
  ($($iso:ident {
    city_level: $city_level:literal $(| $other_city_level:literal)* $(, district_level: $district_level:literal $(| $other_district_level:literal)*)? $(, state_level: $state_level:literal)?
  }),* $(,)?) => {
    static COUNTRIES: [country; [$(stringify!($iso)),*].len()] = [$(country {
      iso: stringify!($iso),
      scenario: scenario {
        region: "02_countries",
        fixture_dir: concat!("02_countries/", stringify!($iso)),
        pbf: concat!(stringify!($iso), ".osm.pbf"),
      },
      world: world_cell::new(),
      city_levels: &[$city_level $(, $other_city_level)*],
      district_levels: &[$($district_level $(, $other_district_level)*)?],
      state_level: [$($state_level,)? STATE_LEVEL][0],
      parameters: include_str!(concat!(stringify!($iso), "/geocode-parameters.csv")),
    }),*];

    $(country_tests!($iso);)*
  };
}

countries!(
  ag {
    city_level: 8,
    state_level: 6
  },
  ar {
    city_level: 8,
    district_level: 5
  },
  bb {
    city_level: 8 | 9 | 10,
    state_level: 6
  },
  bo { city_level: 8 },
  br { city_level: 8 },
  bs {
    city_level: 9,
    state_level: 8
  },
  bz {
    city_level: 7 | 8 | 9
  },
  ca {
    city_level: 8 | 6,
    district_level: 6
  },
  cl { city_level: 8 },
  co { city_level: 6 },
  cr { city_level: 6 },
  cu { city_level: 6 | 8 },
  dm { city_level: 6 | 10 },
  do { city_level: 6 },
  ec { city_level: 6 },
  gd {
    city_level: 8,
    state_level: 6
  },
  gf { city_level: 8 },
  gt { city_level: 6 },
  gy { city_level: 6 },
  hn { city_level: 6 },
  ht { city_level: 8 },
  jm {
    city_level: 9 | 8 | 10,
    state_level: 6
  },
  kn { city_level: 6 },
  lc { city_level: 8 },
  mx {
    city_level: 8 | 6,
    district_level: 6
  },
  ni { city_level: 6 },
  pa { city_level: 6 },
  pe { city_level: 8 },
  pr { city_level: 6 },
  py { city_level: 8 },
  sr { city_level: 6 },
  sv { city_level: 6 },
  tt { city_level: 9 },
  us {
    city_level: 8 | 7 | 6,
    district_level: 7 | 6
  },
  uy { city_level: 8 },
  vc {
    city_level: 8,
    state_level: 6
  },
  ve {
    city_level: 8,
    district_level: 6
  },
);

pub(crate) struct country {
  iso: &'static str,
  scenario: scenario,
  world: world_cell,
  city_levels: &'static [u64],
  district_levels: &'static [u64],
  state_level: u64,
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

#[derive(Clone, Copy, Deserialize, PartialEq)]
#[serde(try_from = "u8")]
enum checkbox {
  unchecked,
  checked,
}

impl TryFrom<u8> for checkbox {
  type Error = String;

  fn try_from(value: u8) -> Result<Self, String> {
    match value {
      0 => Ok(checkbox::unchecked),
      1 => Ok(checkbox::checked),
      other => Err(format!("a cause is 0 or 1, not {other}")),
    }
  }
}

impl From<bool> for checkbox {
  fn from(value: bool) -> Self {
    if value {
      checkbox::checked
    } else {
      checkbox::unchecked
    }
  }
}

type column = (&'static str, u32);

const METERS_PER_QUALITY_FACTOR: f64 = 10.0;
const NOT_MEASURED: u32 = 0;
const COUNTRY_LEVEL: u64 = 2;
const STATE_LEVEL: u64 = 4;
const STREET_LEVEL: u64 = 12;
const NAMES_WITH_A_COMMA: [&str; 2] = [
  "Bogotá, Distrito Capital",
  "Dr. Martin L. King, Jr. Boulevard",
];

fn quality_factor_of(meters: f64) -> u32 {
  (meters / METERS_PER_QUALITY_FACTOR).ceil().max(1.0) as u32
}

#[derive(Deserialize)]
struct parameter {
  input_query: String,
  expected_first_friendly_name: String,
  expected_first_coordinates: String,
  quality_factor: u32,
  compound_number: checkbox,
  wrong_area: checkbox,
  wrong_city: checkbox,
  wrong_number: checkbox,
  wrong_street: checkbox,
  reverse_quality_factor: u32,
  reverse_wrong_street: checkbox,
  not_covered: checkbox,
}

struct expected_name<'a> {
  street: &'a str,
  number: Option<&'a str>,
  areas: Vec<&'a str>,
  city: Option<&'a str>,
  districts: Vec<&'a str>,
  state: Option<&'a str>,
  country: Option<&'a str>,
}

fn starts_with_a_digit(part: &str) -> bool {
  part.starts_with(|c: char| c.is_ascii_digit())
}

fn has_a_digit(part: &str) -> bool {
  part.contains(|c: char| c.is_ascii_digit())
}

// the suffix of a street that answers once per direction has a comma of its own: `(eastbound, part 2)`
fn split_outside_parentheses(text: &str) -> Vec<&str> {
  let mut parts: Vec<&str> = Vec::new();
  let mut start = 0;
  for (at, separator) in text.match_indices(", ") {
    let part = &text[start..at];
    if part.matches('(').count() <= part.matches(')').count() {
      parts.push(part);
      start = at + separator.len();
    }
  }
  parts.push(&text[start..]);
  parts
}

fn parts_of(friendly_name: &str) -> Vec<&str> {
  let parts = |text| {
    split_outside_parentheses(text)
      .into_iter()
      .filter(|part| !part.is_empty())
  };
  NAMES_WITH_A_COMMA
    .iter()
    .find_map(|name| {
      let (before, after) = friendly_name.split_once(name)?;
      Some(parts(before).chain([*name]).chain(parts(after)).collect())
    })
    .unwrap_or_else(|| parts(friendly_name).collect())
}

fn street_number_and_areas_of(friendly_name: &str) -> (&str, Option<&str>, Vec<&str>) {
  let mut areas = parts_of(friendly_name);
  let street = areas.remove(0);
  let number = areas
    .first()
    .is_some_and(|part| starts_with_a_digit(part))
    .then(|| areas.remove(0));
  while areas.pop_if(|part| has_a_digit(part)).is_some() {}
  (street, number, areas)
}

// a label that writes equal names once holds fewer names than the answer has levels; one that writes
// them all counts each repeated name once per copy, so the sum passes the number of levels
fn levels_per_written_name(top: &Value, expected_areas: usize) -> Vec<usize> {
  let levels = top["admin_levels"]
    .as_array()
    .map_or(&[][..], Vec::as_slice);
  let names: Vec<&str> = levels
    .iter()
    .filter(|a| a["level"] != STREET_LEVEL)
    .filter_map(|a| a["name"].as_str())
    .collect();
  let Some(label) = top["friendly_name"].as_str() else {
    return Vec::new();
  };
  let (own_name, _, mut written) = street_number_and_areas_of(label);
  if name_at(top, STREET_LEVEL).is_none() {
    written.insert(0, own_name);
    if expected_areas < names.len() {
      written.dedup();
    }
  }
  let levels_per_name: Vec<usize> = written
    .iter()
    .rev()
    .map(|name| names.iter().filter(|level| *level == name).count())
    .collect();
  if levels_per_name.iter().sum::<usize>() == names.len() {
    levels_per_name
  } else {
    Vec::new()
  }
}

fn with_every_level<'a>(areas: &[&'a str], levels_per_name: &[usize]) -> Vec<&'a str> {
  let levels_per_name = levels_per_name.iter().copied().chain(std::iter::repeat(1));
  let mut every_level: Vec<&str> = areas
    .iter()
    .rev()
    .zip(levels_per_name)
    .flat_map(|(name, levels)| std::iter::repeat_n(*name, levels))
    .collect();
  every_level.reverse();
  every_level
}

impl<'a> expected_name<'a> {
  fn read(friendly_name: &'a str, answered_districts: usize, top: &Value) -> Self {
    let (street, number, written) = street_number_and_areas_of(friendly_name);
    let mut areas = with_every_level(&written, &levels_per_written_name(top, written.len()));
    let country = areas.pop();
    let state = areas.pop();
    let districts = areas.split_off(areas.len().saturating_sub(answered_districts));
    let city = areas.pop();
    expected_name {
      street,
      number,
      areas,
      city,
      districts,
      state,
      country,
    }
  }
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

  fn columns_of_the_address(&self) -> Vec<column> {
    vec![
      ("quality_factor", self.quality_factor),
      ("compound_number", self.compound_number as u32),
      ("wrong_area", self.wrong_area as u32),
      ("wrong_city", self.wrong_city as u32),
      ("wrong_number", self.wrong_number as u32),
      ("wrong_street", self.wrong_street as u32),
    ]
  }

  fn columns_of_the_reference_point(&self) -> Vec<column> {
    vec![
      ("reverse_quality_factor", self.reverse_quality_factor),
      ("reverse_wrong_street", self.reverse_wrong_street as u32),
    ]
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
  parts_of(friendly_name).first().copied().unwrap_or_default()
}

fn observed_by_the_address(country: &country, expected: &parameter, answer: &Value) -> Vec<column> {
  let top = matches(answer).first().unwrap_or(&Value::Null);
  let level = |level: u64| name_at(top, level);
  let city_level = country
    .city_levels
    .iter()
    .copied()
    .find(|&city_level| level(city_level).is_some())
    .unwrap_or(country.city_levels[0]);
  let answered: &[Value] = top["admin_levels"].as_array().map_or(&[], Vec::as_slice);
  let areas: Vec<&str> = (city_level + 1..STREET_LEVEL)
    .rev()
    .flat_map(|level| answered.iter().filter(move |a| a["level"] == level))
    .filter_map(|a| a["name"].as_str())
    .collect();
  let districts: Vec<String> = country
    .district_levels
    .iter()
    .copied()
    .filter(|&district_level| district_level < city_level)
    .filter_map(level)
    .collect();
  let name = expected_name::read(&expected.expected_first_friendly_name, districts.len(), top);
  let cities = answered.iter().filter(|a| a["level"] == city_level);
  let repeats_the_city = cities.count() > 1;
  let states = answered
    .iter()
    .filter(|a| a["level"] == country.state_level);
  let repeats_the_state = states.count() > 1;
  let number_differs = number_of(top) != name.number;
  let is_compound = name.number.is_some_and(|number| number.contains('-'));
  let wrong_area = repeats_the_city
    || repeats_the_state
    || areas != name.areas
    || districts != name.districts
    || level(country.state_level).as_deref() != name.state
    || level(COUNTRY_LEVEL).as_deref() != name.country;
  let factor = if top.is_null() {
    NOT_MEASURED
  } else {
    quality_factor_of(distance_to_the_reference(top, expected))
  };
  // a label that writes equal names once cannot say at which level each one stands
  let reads_as_expected = friendly_name_of(top) == expected.expected_first_friendly_name;
  let flag = |observed: bool| checkbox::from(observed && !reads_as_expected) as u32;
  vec![
    ("quality_factor", factor),
    ("compound_number", flag(number_differs && is_compound)),
    ("wrong_area", flag(wrong_area)),
    (
      "wrong_city",
      flag(level(city_level).as_deref() != name.city),
    ),
    ("wrong_number", flag(number_differs && !is_compound)),
    (
      "wrong_street",
      flag(level(STREET_LEVEL).as_deref() != Some(name.street)),
    ),
  ]
}

fn observed_by_the_reference_point(
  _: &country,
  expected: &parameter,
  answer: &Value,
) -> Vec<column> {
  let street = street_of(&expected.expected_first_friendly_name);
  let nearest = matches(answer)
    .iter()
    .filter(|m| street_of(friendly_name_of(m)) == street)
    .map(|m| distance_to_the_reference(m, expected))
    .min_by(f64::total_cmp);
  vec![
    (
      "reverse_quality_factor",
      nearest.map_or(NOT_MEASURED, quality_factor_of),
    ),
    (
      "reverse_wrong_street",
      checkbox::from(nearest.is_none()) as u32,
    ),
  ]
}

fn differences(written: &[column], observed: &[column]) -> Vec<String> {
  written
    .iter()
    .zip(observed)
    .filter(|(written, observed)| written != observed)
    .map(|((column, written), (_, observed))| {
      format!("`{column}` is {written} in the file and {observed} today")
    })
    .collect()
}

fn describe(columns: &[column]) -> String {
  columns
    .iter()
    .filter(|(_, value)| *value != 0)
    .map(|(column, value)| format!("{column} {value}"))
    .collect::<Vec<_>>()
    .join(", ")
}

struct direction {
  input: fn(&parameter) -> &str,
  written: fn(&parameter) -> Vec<column>,
  observed: fn(&country, &parameter, &Value) -> Vec<column>,
  answers_the_whole_name: bool,
}

const ADDRESS: direction = direction {
  input: |p| &p.input_query,
  written: parameter::columns_of_the_address,
  observed: observed_by_the_address,
  answers_the_whole_name: true,
};

const REFERENCE_POINT: direction = direction {
  input: |p| &p.expected_first_coordinates,
  written: parameter::columns_of_the_reference_point,
  observed: observed_by_the_reference_point,
  answers_the_whole_name: false,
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
  let mut within_the_first_step = 0;
  let mut known_misses = 0;
  let mut surprises: Vec<String> = Vec::new();
  for (line, expected) in &parameters {
    let input = (direction.input)(expected);
    let row = format!("{file}:{line} {input:?}");
    if expected.not_covered == checkbox::checked {
      known_misses += 1;
      println!("{row} ... not covered by the map");
      continue;
    }
    let answer = answer_of(w, &s, input).unwrap_or_else(|e| panic!("{row} {e}"));
    let written = (direction.written)(expected);
    let observed = (direction.observed)(country, expected, &answer);
    let (factor, causes) = observed.split_first().expect("the factor comes first");
    let no_cause = causes.iter().all(|(_, value)| *value == 0);
    let mut problems = differences(&written, &observed);
    let top = matches(&answer).first().map_or("nothing", friendly_name_of);
    if direction.answers_the_whole_name && no_cause && top != expected.expected_first_friendly_name
    {
      problems.push("no column tells the two names apart".to_string());
    }
    if !problems.is_empty() {
      println!("{row} ... FAILED");
      surprises.push(format!("{row} answered {top:?}: {}", problems.join(", ")));
      continue;
    }
    let described = describe(&observed);
    if no_cause {
      right += 1;
      within_the_first_step += usize::from(factor.1 == 1);
      println!("{row} ... ok, {described}");
    } else {
      known_misses += 1;
      println!("{row} ... known miss, {described}");
    }
  }

  let summary = format!(
    "{file}: {right} of {} right, {within_the_first_step} of them within \
     {METERS_PER_QUALITY_FACTOR} m, {known_misses} known misses, {} surprises",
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
      .filter(|entry| entry.path().join("geocode-parameters.csv").is_file())
      .map(|entry| entry.file_name().to_string_lossy().into_owned())
      .collect();
  let listed: BTreeSet<String> = COUNTRIES.iter().map(|c| c.iso.to_string()).collect();
  assert_eq!(
    folders, listed,
    "every folder of a country goes in `countries!`"
  );
}
