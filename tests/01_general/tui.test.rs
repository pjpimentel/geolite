use crate::admin_level_hierarchy::{area, resolved_at, street};
use crate::common::harness::merged_way_ids_of;
use crate::common::leaf::{MAP_COLUMNS, MAP_ROWS, assert_the_map_fits, leaf, leaf_of, opened};
use crate::common::query::{first, matches, name_at};
use crate::extract::REGENERATE;
use crate::general::world;
use crate::street_merge::{EUCLIDES_GONZAGA_QUERY, way};

const COUNTRY: u64 = 1;
const CITY: u64 = 3;
const NEIGHBORHOOD: u64 = 5;
const STREET: u64 = 10;

const EUCLIDES_PATH: &str = "Brasil/São Paulo/Santos/Gonzaga/Rua Euclides da Cunha";
// the rua professor torres homem of embaré carries the post code 11025-020
const POST_CODED_PATH: &str = "Brasil/São Paulo/Santos/Embaré/Rua Professor Torres Homem";
const POST_CODED_QUERY: &str = "rua professor torres homem, embare, santos";
// conjunto habitacional jaú lies inside aparecida, both of level 10
const NESTED_PATH: &str =
  "Brasil/São Paulo/Santos/Aparecida/Conjunto Habitacional Jaú/Rua Aureliano Coutinho";
const NESTED_QUERY: &str = "rua aureliano coutinho, conjunto habitacional jau, santos";
// rua bento de abreu runs through boqueirão and embaré
const CROSSING_QUERY: &str = "rua bento de abreu, santos";
// rua euclides de campos hangs straight from santos, inside no neighbourhood
const NO_NEIGHBOURHOOD_PATH: &str =
  "Brasil/São Paulo/Santos/no neighborhood/Rua Euclides de Campos";
const NO_NEIGHBOURHOOD_QUERY: &str = "rua euclides de campos, santos";
// avenida santos dumont, straight under guarujá, is folded from 86 ways, the most of the fixture
const MANY_WAYS_PATH: &str = "Brasil/São Paulo/Guarujá/no neighborhood/Avenida Santos Dumont";
const MANY_WAYS_STREET: u64 = 48_452_901;

fn row(level: &str, inside: &str, name: &str) -> (String, String, String) {
  (level.to_string(), inside.to_string(), name.to_string())
}

// the rows of a listing printed without a terminal, cut by the widths the line of dashes draws:
// the level, the places inside (blank for a street) and the name, which may hold any spacing
fn listed(stdout: &str) -> Vec<(String, String, String)> {
  let mut lines = stdout.lines().skip(1);
  let widths: Vec<usize> = lines
    .next()
    .unwrap_or("")
    .split("  ")
    .map(str::len)
    .collect();
  let &[level_w, inside_w, _] = widths.as_slice() else {
    return Vec::new();
  };
  lines
    .map(|line| {
      let chars: Vec<char> = line.chars().collect();
      let cut = |from: usize, to: usize| -> String {
        chars[from.min(chars.len())..to.min(chars.len())]
          .iter()
          .collect::<String>()
          .trim()
          .to_string()
      };
      let inside_from = level_w + 2;
      let name_from = inside_from + inside_w + 2;
      (
        cut(0, level_w),
        cut(inside_from, inside_from + inside_w),
        cut(name_from, chars.len()),
      )
    })
    .collect()
}

// 00.00. the level opened is the deepest the base holds: in a base without streets the city is
// listed counting nothing and opens its address, drawn inside the country, with a line for every
// level of the scale up to the street
#[test]
#[ignore]
fn _00_00_the_deepest_level_of_a_base_without_streets_is_the_one_opened() {
  let w = world();
  let dir = resolved_at(
    w,
    "tui_deepest_is_a_city",
    &[
      area(COUNTRY, 2, "Country", [-10.0, -10.0], [20.0, 10.0]),
      area(CITY, 8, "City", [-2.0, -2.0], [5.0, 5.0]),
    ],
  );

  let listed = w.geolite_in(&dir, &["tui", "Country"]);
  assert_eq!(listed.status, 0, "stderr: {}", listed.stderr);
  assert_eq!(
    listed
      .stdout
      .lines()
      .last()
      .map(|line| line.split_whitespace().collect::<Vec<_>>()),
    Some(vec!["city", "City"]),
    "the deepest level counts nothing:\n{}",
    listed.stdout
  );

  let leaf = opened(w, &dir, "Country/City");
  assert_eq!(
    leaf.own_names(),
    [
      "name",
      "label",
      "country code",
      "point",
      "osm relation",
      "id"
    ]
  );
  assert_eq!(leaf.field("name"), Some("City"));
  assert_eq!(leaf.field("label"), Some("City, Country"));
  assert_eq!(leaf.field("country code"), Some("BR"));
  assert_eq!(leaf.field("point"), Some("1.50000, 1.50000"));
  assert_eq!(leaf.field("osm relation"), Some("3"));
  assert_eq!(
    leaf.levels_held(),
    [
      ("2 (country)", "Country (relation 1)"),
      ("8 (city)", "City (relation 3)")
    ]
  );
  assert_eq!(
    leaf.levels_absent().join(", "),
    "1 (continent), 3 (region), 4 (state), 5 (district), 6 (county), 7 (municipality), \
     9 (locality), 10 (neighborhood), 12 (street)"
  );
  assert_the_map_fits(&leaf);
  assert!(leaf.outline_glyphs() > 0, "the country is drawn");
}

// 00.01. the map is framed on the area the place was opened from and keeps the shape of the
// ground: a square city is drawn as wide as it is tall, a cell being twice as tall as it is wide,
// and a street along its south is drawn flat in the lower half of it
#[test]
#[ignore]
fn _00_01_the_map_draws_the_street_inside_the_area_it_was_opened_from() {
  let w = world();
  let dir = resolved_at(
    w,
    "tui_street_inside_a_city",
    &[
      area(COUNTRY, 2, "Country", [-10.0, -10.0], [20.0, 10.0]),
      area(CITY, 8, "City", [-2.0, -2.0], [5.0, 5.0]),
      street(STREET, "Street", &[[-1.0, 0.0], [4.0, 0.0]]),
    ],
  );

  let leaf = opened(w, &dir, "Country/City/Street");

  assert_eq!(leaf.field("osm way"), Some("10"));
  assert_eq!(
    leaf.levels_held(),
    [
      ("2 (country)", "Country (relation 1)"),
      ("8 (city)", "City (relation 3)"),
      ("12 (street)", "Street (way 10)")
    ]
  );
  assert_the_map_fits(&leaf);
  let ((top, bottom), (left, right)) = leaf.shape_box().expect("the street is drawn");
  assert_eq!(top, bottom, "a street along a parallel is drawn on one row");
  assert!(
    top > MAP_ROWS / 2,
    "the street runs south of the middle of the city, row {top}"
  );
  let drawn = right - left + 1;
  let city = leaf
    .map
    .iter()
    .map(|line| line.trim_start().chars().count())
    .max()
    .unwrap_or(0);
  assert!(
    (city as f64 / (MAP_ROWS as f64 * 2.0) - 1.0).abs() < 0.2,
    "a square of {city} columns over {MAP_ROWS} rows is not a square"
  );
  assert!(
    (drawn as f64 / city as f64 - 5.0 / 7.0).abs() < 0.1,
    "the street takes five of the seven degrees of the city: {drawn} of {city} columns"
  );
  assert!(city < MAP_COLUMNS);
}

// 00.02. a place opened from the roots has no area around it: the map is framed on the place
// itself and the address holds no area at any level but its own
#[test]
#[ignore]
fn _00_02_a_place_with_no_area_above_it_is_framed_on_itself() {
  let w = world();
  let dir = resolved_at(
    w,
    "tui_street_at_the_roots",
    &[street(STREET, "Street", &[[-1.0, 0.0], [4.0, 0.0]])],
  );

  let leaf = opened(w, &dir, "Street");

  assert_eq!(
    leaf.own_names(),
    ["name", "label", "country code", "point", "osm way", "id"]
  );
  assert_eq!(leaf.field("label"), Some("Street"));
  assert_eq!(leaf.levels_held(), [("12 (street)", "Street (way 10)")]);
  assert_eq!(leaf.levels_absent().len(), 10);
  assert_the_map_fits(&leaf);
  assert_eq!(leaf.outline_glyphs(), 0, "nothing is around it");
  let (_, (left, right)) = leaf.shape_box().expect("the street is drawn");
  assert!(
    right - left + 1 > MAP_COLUMNS * 8 / 10,
    "the street takes the width of the map, less the margins: {left}..{right}"
  );
}

// 00.03. the levels of the path are one per line, from the smallest of the scale to the street:
// a street outside every neighbourhood keeps the line of the level its path lacks
#[test]
#[ignore]
fn _00_03_a_level_the_path_lacks_keeps_its_line() {
  let w = world();
  let dir = resolved_at(
    w,
    "tui_street_outside_the_neighbourhood",
    &[
      area(COUNTRY, 2, "Country", [-10.0, -10.0], [20.0, 10.0]),
      area(CITY, 8, "City", [-2.0, -2.0], [5.0, 5.0]),
      area(NEIGHBORHOOD, 10, "Neighborhood", [2.0, 2.0], [4.0, 4.0]),
      street(STREET, "Street", &[[-1.0, 0.0], [1.0, 0.0]]),
    ],
  );

  let leaf = opened(w, &dir, "Country/City/no neighborhood/Street");

  assert_eq!(
    leaf.field("admin level 8 (city)"),
    Some("City (relation 3)")
  );
  assert_eq!(leaf.field("admin level 10 (neighborhood)"), Some("n/a"));
  assert_eq!(leaf.levels_held().len(), 3);
}

// 00.04. a data path of several bases is listed from a folder per base, named after its
// country, and a path starts with it
#[test]
#[ignore]
fn _00_04_a_data_path_of_several_bases_lists_a_folder_per_base() {
  let w = world();
  let dir = w.world_copy("tui_two_bases");
  w.copy_base_into(&dir, "ar");

  let listed = w.geolite_in(&dir, &["tui"]);
  assert_eq!(listed.status, 0, "stderr: {}", listed.stderr);
  let rows: Vec<Vec<&str>> = listed
    .stdout
    .lines()
    .skip(2)
    .map(|line| line.split_whitespace().collect())
    .collect();
  assert_eq!(rows, [vec!["base", "1", "AR"], vec!["base", "1", "BR"]]);

  let entered = w.geolite_in(&dir, &["tui", "AR"]);
  assert_eq!(entered.status, 0, "stderr: {}", entered.stderr);
  assert_eq!(
    entered
      .stdout
      .lines()
      .last()
      .map(|line| line.split_whitespace().collect::<Vec<_>>()),
    Some(vec!["country", "27", "Brasil"]),
    "the folder of a base lists its roots:\n{}",
    entered.stdout
  );
}

// 00.05. without a terminal the tui prints the folder of a path, the roots by default,
// walking the downward reads over the fixture level by level, the places lacking a level first,
// each folder counting the places directly inside it
#[test]
#[ignore]
fn _00_05_the_tui_lists_the_roots_and_the_folders_of_a_path_when_stdout_is_not_a_terminal() {
  let w = world();
  let roots = w.geolite(&["tui"]);
  assert_eq!(roots.status, 0, "stderr: {}", roots.stderr);
  assert_eq!(
    listed(&roots.stdout),
    [row("country", "27", "Brasil")],
    "the country and its states; {REGENERATE}"
  );

  let state = w.geolite(&["tui", "Brasil/São Paulo"]);
  assert_eq!(state.status, 0, "stderr: {}", state.stderr);
  let rows = listed(&state.stdout);
  assert_eq!(
    rows.first(),
    Some(&row("city", "2307", "no city")),
    "the places lacking a city come first, in a folder of their own; {REGENERATE}"
  );
  assert_eq!(rows.len() - 1, 12, "{REGENERATE}");
  assert!(rows[1..].iter().all(|(level, _, _)| level == "city"));
  assert!(
    rows.contains(&row("city", "210", "Santos")),
    "a city counts the places directly inside it; {REGENERATE}"
  );

  let santos = w.geolite(&["tui", "Brasil/São Paulo/Santos"]);
  assert_eq!(santos.status, 0, "stderr: {}", santos.stderr);
  let rows = listed(&santos.stdout);
  assert_eq!(
    rows.first(),
    Some(&row("neighborhood", "177", "no neighborhood")),
    "the streets lacking a neighbourhood come first, in a folder of their own; {REGENERATE}"
  );
  assert_eq!(rows.len() - 1, 33, "{REGENERATE}");
  assert!(
    rows[1..]
      .iter()
      .all(|(level, _, _)| level == "neighborhood")
  );
  assert!(rows.iter().any(|(_, _, name)| name == "Aparecida"));
  assert_eq!(
    w.geolite(&["tui", "brasil/são paulo/santos"]).stdout,
    santos.stdout,
    "the case of a path is ignored"
  );

  let outside = w.geolite(&["tui", "Brasil/São Paulo/Santos/no neighborhood"]);
  assert_eq!(outside.status, 0, "stderr: {}", outside.stderr);
  let rows = listed(&outside.stdout);
  assert_eq!(rows.len(), 177, "{REGENERATE}");
  assert!(
    rows
      .iter()
      .all(|(level, inside, _)| level == "street" && inside.is_empty()),
    "the streets of the city inside no neighbourhood, counting nothing"
  );

  let cubatao = w.geolite(&["tui", "Brasil/São Paulo/Cubatão"]);
  assert_eq!(cubatao.status, 0, "stderr: {}", cubatao.stderr);
  assert_eq!(
    cubatao.stdout.trim(),
    "no places under Brasil / São Paulo / Cubatão",
    "a clipped city holds nothing"
  );
}

// 00.06. a place outside every country is listed at the roots, in a folder of its own that comes
// first
#[test]
#[ignore]
fn _00_06_a_place_outside_every_country_is_listed_in_a_folder_of_its_own() {
  let w = world();
  let dir = resolved_at(
    w,
    "tui_city_outside_the_country",
    &[
      area(COUNTRY, 2, "Country", [-10.0, -10.0], [20.0, 10.0]),
      area(CITY, 8, "City", [30.0, 30.0], [35.0, 35.0]),
    ],
  );

  let roots = w.geolite_in(&dir, &["tui"]);
  assert_eq!(roots.status, 0, "stderr: {}", roots.stderr);
  assert_eq!(
    listed(&roots.stdout),
    [
      row("country", "1", "no country"),
      row("country", "0", "Country")
    ]
  );
}

// the leaf of a path, and the top match the api answers for the query that names the same path
fn leaf_and_answer(path: &str, query: &str) -> (leaf, serde_json::Value) {
  let w = world();
  (
    leaf_of(&w.geolite(&["tui", path])),
    first(&w.run(&[query])).clone(),
  )
}

fn assert_the_leaf_is_the_answer(leaf: &leaf, answered: &serde_json::Value) {
  assert_eq!(leaf.field("label"), answered["friendly_name"].as_str());
  assert_eq!(leaf.field("id"), answered["id"].as_str());
}

// 01.00. a path that leads nowhere is refused, naming the segment and the folder
#[test]
#[ignore]
fn _01_00_the_tui_refuses_an_unknown_path() {
  let out = world().geolite(&["tui", "Brasil/Nowhere"]);
  assert_eq!(out.status, 1, "stderr: {}", out.stderr);
  assert!(
    out.stderr.contains("no 'Nowhere' under 'Brasil'"),
    "stderr: {}",
    out.stderr
  );
}

// 01.01. the deepest level is not entered but opened: without a terminal the tui prints
// the address the api answers for the path and, below it, the street drawn inside the
// neighbourhood it was opened from
#[test]
#[ignore]
fn _01_01_the_tui_prints_the_address_and_the_map_of_a_street_when_stdout_is_not_a_terminal() {
  let w = world();
  let leaf = leaf_of(&w.geolite(&["tui", EUCLIDES_PATH]));
  let answered = first(&w.run(&[EUCLIDES_GONZAGA_QUERY])).clone();

  assert_eq!(
    leaf.own_names(),
    ["name", "label", "country code", "point", "osm ways", "id"],
    "{REGENERATE}"
  );
  assert_eq!(leaf.field("name"), Some("Rua Euclides da Cunha"));
  assert_eq!(leaf.field("label"), answered["friendly_name"].as_str());
  assert_eq!(leaf.field("id"), answered["id"].as_str());
  assert_eq!(leaf.field("country code"), Some("BR"));
  assert_eq!(
    leaf.field("point"),
    Some(format!("{:.5}, {:.5}", answered["latitude"], answered["longitude"]).as_str())
  );
  assert_eq!(
    leaf.field("osm ways"),
    Some("38791238, 483127426, 483127429, 858402097, 858402098"),
    "{REGENERATE}"
  );
  assert_eq!(
    leaf.levels_held(),
    [
      ("2 (country)", "Brasil (relation 59470)"),
      ("4 (state)", "São Paulo (relation 298204)"),
      ("8 (city)", "Santos (relation 298442)"),
      ("10 (neighborhood)", "Gonzaga (relation 4282884)"),
      (
        "12 (street)",
        "Rua Euclides da Cunha (ways 38791238, 483127426, 483127429, 858402097, 858402098)"
      ),
    ],
    "{REGENERATE}"
  );
  assert_eq!(
    leaf.levels_absent().join(", "),
    "1 (continent), 3 (region), 5 (district), 6 (county), 7 (municipality), 9 (locality)"
  );

  assert_the_map_fits(&leaf);
  assert!(leaf.outline_glyphs() > 0, "the neighbourhood is drawn");
  assert!(leaf.shape_box().is_some(), "the street is drawn");
}

// 01.02. the deepest level holds nothing, so a path that goes on below it is refused
#[test]
#[ignore]
fn _01_02_the_tui_refuses_a_path_below_the_deepest_level() {
  let below = format!("{EUCLIDES_PATH}/Nowhere");
  let out = world().geolite(&["tui", &below]);
  assert_eq!(out.status, 1, "stderr: {}", out.stderr);
  assert!(
    out.stderr.contains(
      "no 'Nowhere' under 'Brasil / São Paulo / Santos / Gonzaga / Rua Euclides da Cunha'"
    ),
    "stderr: {}",
    out.stderr
  );
}

// 01.03. a street that carries a post code shows it, between the label and the country
// code, and it is the one the api answers
#[test]
#[ignore]
fn _01_03_the_leaf_shows_the_post_code_of_a_street_that_has_one() {
  let (leaf, answered) = leaf_and_answer(POST_CODED_PATH, POST_CODED_QUERY);
  assert_eq!(
    leaf.own_names(),
    [
      "name",
      "label",
      "post code",
      "country code",
      "point",
      "osm way",
      "id"
    ],
    "{REGENERATE}"
  );
  assert_eq!(leaf.field("post code"), Some("11025-020"), "{REGENERATE}");
  assert_eq!(
    leaf.field("post code"),
    answered["attributes"]["post_code"].as_str()
  );
  assert_the_leaf_is_the_answer(&leaf, &answered);
}

// 01.04. a neighbourhood inside a neighbourhood puts two areas of level 10 in the path,
// and the leaf writes one line for each, the nearest first
#[test]
#[ignore]
fn _01_04_two_areas_of_one_level_in_a_path_are_two_lines() {
  let (leaf, answered) = leaf_and_answer(NESTED_PATH, NESTED_QUERY);
  let neighbourhoods: Vec<&str> = leaf
    .levels_held()
    .into_iter()
    .filter(|(level, _)| *level == "10 (neighborhood)")
    .map(|(_, area)| area)
    .collect();
  assert_eq!(
    neighbourhoods,
    [
      "Conjunto Habitacional Jaú (way 196616079)",
      "Aparecida (relation 4074000)"
    ],
    "{REGENERATE}"
  );
  assert_the_leaf_is_the_answer(&leaf, &answered);
}

// 01.05. a street through two neighbourhoods is opened under each one, and each leaf is
// the answer of its own path: the label of that neighbourhood and the id of that path
#[test]
#[ignore]
fn _01_05_a_street_through_two_neighbourhoods_opens_under_each_with_the_id_of_that_path() {
  let w = world();
  let answers = w.run(&[CROSSING_QUERY]);
  let ids: Vec<String> = ["Boqueirão", "Embaré"]
    .into_iter()
    .map(|neighbourhood| {
      let path = format!("Brasil/São Paulo/Santos/{neighbourhood}/Rua Bento de Abreu");
      let leaf = leaf_of(&w.geolite(&["tui", &path]));
      let answered = matches(&answers)
        .iter()
        .find(|m| name_at(m, 10).as_deref() == Some(neighbourhood))
        .unwrap_or_else(|| panic!("no answer under {neighbourhood}; {REGENERATE}"));
      assert_the_leaf_is_the_answer(&leaf, answered);
      leaf.field("id").expect("a leaf carries its id").to_string()
    })
    .collect();
  assert_ne!(ids[0], ids[1], "two paths of one street are two ids");
}

// 01.06. `no neighborhood` is a folder and not an area, so a street opened from it
// answers under its city, with the label and the id the api gives that path
#[test]
#[ignore]
fn _01_06_a_street_opened_from_no_neighborhood_answers_under_its_city() {
  let (leaf, answered) = leaf_and_answer(NO_NEIGHBOURHOOD_PATH, NO_NEIGHBOURHOOD_QUERY);
  assert_eq!(
    leaf.field("label"),
    Some("Rua Euclides de Campos, Santos, São Paulo, Brasil"),
    "{REGENERATE}"
  );
  assert!(
    leaf.levels_absent().contains(&"10 (neighborhood)"),
    "the path has no neighbourhood"
  );
  assert_the_leaf_is_the_answer(&leaf, &answered);
}

// 01.07. without a terminal a field is never broken, however long: the avenue folded
// from the most ways names every one of them on one line
#[test]
#[ignore]
fn _01_07_a_field_longer_than_the_map_is_printed_on_one_line() {
  let w = world();
  let leaf = leaf_of(&w.geolite(&["tui", MANY_WAYS_PATH]));
  let ways = merged_way_ids_of(&w.open_sqlite(), way(MANY_WAYS_STREET))
    .unwrap_or_else(|| panic!("the avenue is not folded; {REGENERATE}"));
  let written = ways
    .iter()
    .map(u64::to_string)
    .collect::<Vec<_>>()
    .join(", ");
  assert!(
    written.chars().count() > MAP_COLUMNS,
    "the field must not fit the map: {REGENERATE}"
  );
  assert_eq!(leaf.field("osm ways"), Some(written.as_str()));
}
