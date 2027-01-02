use crate::common::ask::ask;
use crate::common::harness::{
  assert_in_order, encode, get, packed_entries, plain, record_of, relabel_country, request,
  scenario, world, world_cell,
};
use crate::common::query::{countries_of, files_of, first, id_of, kind_of, matches, number_of};
use crate::extract::{REGENERATE, extracted};
use crate::house_number::{HOUSE_NUMBERS, NODE_OF_197};
use crate::isolated_admin_levels::NOTHING_ISOLATED;
use crate::street_merge::{NUMBERS_MOVED, TEXT_QUERY, merged_summary};
use serde_json::{Value, json};

pub static SCENARIO: scenario = scenario {
  region: "01_general",
  fixture_dir: "01_general",
  pbf: "brazil.osm.pbf",
};

pub(crate) static WORLD: world_cell = world_cell::new();

pub(crate) fn world() -> &'static world {
  WORLD.get(&SCENARIO)
}

const ANY_TEXT: &str = "rua";
const ANY_POINT: &str = "-23.970949,-46.318730";
const UNPARSABLE_WKT: &str = "POLYGON((0 0, 1 1";
const SCENARIOS: [&str; 4] = [
  "from_osm_data",
  "presumed_from_multiple_references_from_street",
  "presumed_from_one_ref_from_street",
  "presumed_from_constants",
];

// 00.00. pipeline integrity
#[test]
#[ignore]
fn _00_00_build_exits_zero() {
  let w = world();
  assert_eq!(
    w.build_status, 0,
    "build failed; stderr: {}",
    w.build_stderr
  );
}

// 00.01. pipeline integrity
#[test]
#[ignore]
fn _00_01_build_prints_every_stage_banner_in_order() {
  let w = world();
  let stdout = &w.build_stdout;
  let stages = [
    "── download",
    "── extract-osm-pbf-blob-chunks",
    "── extract-osm-pbf-header",
    "── extract-osm-pbf-data",
    "── extract-osm-admin-levels",
    "── extract-osm-house-numbers",
    "── index-admin-levels-hierarchy",
    "── optimize-delete-isolated-admin-levels",
    "── optimize-merge-admin-levels",
    "── index-addresses",
    "── index-coordinates",
    "── optimize-delete-intermediary-data",
    "── optimize-house-numbers",
    "── optimize-sqlite-file",
  ];
  let mut previous = 0usize;
  for stage in stages {
    let at = stdout
      .find(stage)
      .unwrap_or_else(|| panic!("stage {stage:?} never ran:\n{stdout}"));
    assert!(at >= previous, "stage {stage:?} ran out of order");
    previous = at;
  }
}

// 00.02. pipeline integrity
#[test]
#[ignore]
fn _00_02_build_skips_the_download_stage_for_a_local_source() {
  let w = world();
  assert!(
    plain(&w.build_stdout).contains("skipping download"),
    "a local source must skip the download stage:\n{}",
    w.build_stdout
  );
  assert!(
    !w.build_stderr
      .contains("is not a valid url nor a known geofabrik id"),
    "a local source must never be resolved against the geofabrik index:\n{}",
    w.build_stderr
  );
}

// 00.03. pipeline integrity: the base is one file, its sqlite pages followed by its tantivy index
#[test]
#[ignore]
fn _00_03_the_packed_base_holds_the_sqlite_pages_and_the_tantivy_index() {
  let w = world();
  let base = std::fs::metadata(&w.sqlite_path).expect("the base must exist");
  assert!(base.len() > 0, "the base must not be empty");
  let page_size: u32 = w
    .open_sqlite()
    .query_row("PRAGMA page_size", [], |r| r.get(0))
    .expect("failed to read the page size");
  assert_eq!(page_size, 16_384, "the pages a base is written with");
  assert!(
    packed_entries(&w.sqlite_path)
      .iter()
      .any(|name| name == "meta.json"),
    "the tantivy index must have been committed into the base"
  );
}

// 00.04. pipeline integrity
#[test]
#[ignore]
fn _00_04_optimize_deletes_the_osm_data_sibling() {
  let w = world();
  assert!(
    !w.data_path.join("osm_data.sqlite3").exists(),
    "the intermediary osm_data database must be deleted by the optimize stage"
  );
}

// 00.05. pipeline integrity: optimize deletes every pbf under data_path; the copy lives beside it
#[test]
#[ignore]
fn _00_05_optimize_leaves_every_pbf_outside_data_path_alone() {
  let w = world();
  // optimize deletes every *.osm.pbf under data_path. the source copy is deliberately a
  // sibling of data_path rather than a child, so it survives — and so does the fixture.
  assert!(
    w.pbf.exists(),
    "the source copy lives outside data_path and must survive the optimize stage"
  );
  assert!(
    !w.data_path.join(w.scenario.pbf).exists(),
    "no pbf may be left inside data_path after optimize"
  );
  assert!(
    w.scenario.pbf_path().exists(),
    "the committed fixture must never be deleted by a test run"
  );
}

// 00.06. pipeline integrity
#[test]
#[ignore]
fn _00_06_extracted_admin_levels_cover_only_the_levels_of_the_country() {
  let w = world();
  let conn = w.open_sqlite();
  let mut stmt = conn
    .prepare(
      "SELECT admin_level, COUNT(*) FROM admin_levels GROUP BY admin_level \
       ORDER BY admin_level",
    )
    .expect("failed to prepare");
  let rows: Vec<(u8, i64)> = stmt
    .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
    .expect("failed to query")
    .map(|r| r.expect("failed to read a row"))
    .collect();

  let levels: Vec<u8> = rows.iter().map(|(l, _)| *l).collect();
  assert_eq!(
    levels,
    vec![2, 4, 8, 10, 12],
    "the country of each element decides which levels are extracted; the discarded ones are \
     present in the fixture and must have been left out. got {rows:?}"
  );
  for discarded in [3, 5, 6, 7, 9] {
    assert!(
      !levels.contains(&discarded),
      "level {discarded} is in the fixture and must not have been extracted"
    );
  }
}

// 00.07. pipeline integrity
#[test]
#[ignore]
fn _00_07_hierarchy_is_populated_for_every_admin_level() {
  let w = world();
  let conn = w.open_sqlite();
  let levels: i64 = conn
    .query_row("SELECT COUNT(*) FROM admin_levels", [], |r| r.get(0))
    .expect("failed to count admin_levels");
  let hierarchy: i64 = conn
    .query_row(
      "SELECT COUNT(DISTINCT admin_level_id) FROM admin_levels_edges",
      [],
      |r| r.get(0),
    )
    .expect("failed to count admin_levels_edges");
  assert_eq!(
    levels, hierarchy,
    "every admin level must get at least one edge, a root's included"
  );
}

// 00.08. pipeline integrity
#[test]
#[ignore]
fn _00_08_house_numbers_were_extracted_and_linked() {
  let w = world();
  let conn = w.open_sqlite();
  let total: i64 = conn
    .query_row("SELECT COUNT(*) FROM house_numbers", [], |r| r.get(0))
    .expect("failed to count house_numbers");
  assert!(total > 0, "the fixture carries addr:housenumber nodes");

  let orphans: i64 = conn
    .query_row(
      "SELECT COUNT(*) FROM house_numbers h \
       LEFT JOIN admin_levels a ON a.id = h.admin_level_id WHERE a.id IS NULL",
      [],
      |r| r.get(0),
    )
    .expect("failed to check the foreign key");
  assert_eq!(orphans, 0, "every house number must point at a street row");
}

// 00.10. pipeline integrity: the house-number count and the optimize steps, in order
#[test]
#[ignore]
fn _00_10_the_build_reports_the_house_numbers_it_linked_and_the_optimize_steps() {
  let w = world();
  let stdout = plain(&w.build_stdout);
  let house_numbers = format!("extracted {HOUSE_NUMBERS} house numbers in");
  let mut at = 0;
  for line in [
    house_numbers.as_str(),
    "── optimize-delete-intermediary-data",
    "deleted osm_data.sqlite3",
    "deleted 1 tables in",
    "optimizing house numbers...",
    "optimized house numbers in",
    "optimizing sqlite file...",
    "optimized sqlite in",
    "after   osm_data:",
  ] {
    let found = stdout[at..]
      .find(line)
      .unwrap_or_else(|| panic!("missing {line:?} after offset {at}; {REGENERATE}:\n{stdout}"));
    at += found + line.len();
  }
}

// 00.11. pipeline integrity: the build folds the streets after the hierarchy the rule reads and
// before the two indexes that hold one entry per row
#[test]
#[ignore]
fn _00_11_the_build_folds_the_streets_between_the_hierarchy_and_the_search_indexes() {
  let stdout = plain(&world().build_stdout);
  let numbers_moved = format!("{NUMBERS_MOVED} house numbers moved");
  assert_in_order(
    &stdout,
    &[
      "indexed hierarchy in",
      "── optimize-delete-isolated-admin-levels",
      NOTHING_ISOLATED,
      "── optimize-merge-admin-levels",
      merged_summary().as_str(),
      numbers_moved.as_str(),
      "── index-addresses",
      "indexed addresses in",
      "── index-coordinates",
      "indexed coordinates in",
      "── optimize-delete-intermediary-data",
    ],
  );
}

// 00.12. pipeline integrity: one segment, whatever the threads that indexed it
#[test]
#[ignore]
fn _00_12_the_tantivy_index_of_a_base_is_one_segment() {
  let segments = packed_entries(&world().sqlite_path)
    .iter()
    .filter(|name| name.ends_with(".term"))
    .count();
  assert_eq!(
    segments, 1,
    "the same text scores differently in two segments"
  );
}

// 00.13. pipeline integrity
#[test]
#[ignore]
fn _00_13_header_stage_reports_the_fixture_generator() {
  let w = world();
  assert!(
    w.build_stdout.contains("geolite-e2e-fixture/1"),
    "the header stage must report the generator written by build-fixture.sh"
  );
}

// 01.00. contract
#[test]
#[ignore]
fn _01_00_coordinates_query_prints_pretty_printed_json() {
  let w = world();
  let out = w.geolite(&["query", ANY_POINT]);
  assert_eq!(out.status, 0, "stderr: {}", out.stderr);
  serde_json::from_str::<Value>(&out.stdout).expect("stdout must be valid json");
  // to_string_pretty, not to_string: two-space indentation and `service` first, in
  // declaration order. re-rendering through a Value would sort the keys.
  assert!(
    out
      .stdout
      .starts_with("{\n  \"service\": \"coordinates_to_address\",\n  \"databases\": [")
      && out.stdout.contains("\n  ],\n  \"matches\": ["),
    "unexpected output shape: {}",
    &out.stdout[..out.stdout.len().min(120)]
  );
  assert!(
    out.stdout.contains("\n      \"friendly_name\": "),
    "nested keys must stay indented"
  );
}

// 01.01. contract
#[test]
#[ignore]
fn _01_01_coordinates_query_reports_the_coordinates_service() {
  assert_eq!(
    world().run(&[ANY_POINT])["service"],
    "coordinates_to_address"
  );
}

// 01.02. contract
#[test]
#[ignore]
fn _01_02_coordinate_matches_carry_a_house_number_and_omit_the_relevance_signals() {
  let result = world().run(&[ANY_POINT]);
  let top = first(&result);
  assert!(
    number_of(top).is_some(),
    "every street a point answers carries a number"
  );
  assert!(
    kind_of(top).is_some_and(|kind| SCENARIOS.contains(&kind)),
    "the number names the scenario it came from: {top:#}"
  );
  assert!(
    top["similarity"].is_null(),
    "similarity belongs to the text path"
  );
  assert!(top["score"].is_null(), "score belongs to the text path");
}

// 01.03. contract
#[test]
#[ignore]
fn _01_03_result_count_never_exceeds_max_results() {
  assert!(
    matches(&world().run(&[ANY_POINT])).len() <= 10,
    "MAX_RESULTS is 10"
  );
}

// 01.04. contract
#[test]
#[ignore]
fn _01_04_text_query_reports_the_text_service() {
  assert_eq!(world().run(&[ANY_TEXT])["service"], "text_to_address");
}

// 01.05. contract: an answer names its levels and never carries their shape
#[test]
#[ignore]
fn _01_05_no_answer_of_geocode_carries_a_geometry() {
  for input in [ANY_TEXT, ANY_POINT] {
    for m in matches(&world().run(&[input])) {
      for level in m["admin_levels"]
        .as_array()
        .expect("admin_levels must be an array")
      {
        assert!(level.get("wkt").is_none(), "{input}: {level}");
      }
    }
  }
}

// 01.06. contract
#[test]
#[ignore]
fn _01_06_version_prints_the_crate_version() {
  let w = world();
  let out = w.geolite(&["--version"]);
  assert_eq!(out.status, 0);
  assert!(
    out.stdout.contains(env!("CARGO_PKG_VERSION")),
    "got {:?}",
    out.stdout
  );
}

// 01.07. contract
#[test]
#[ignore]
fn _01_07_help_lists_every_subcommand() {
  let w = world();
  let out = w.geolite(&["--help"]);
  assert_eq!(out.status, 0);
  for command in [
    "osm-pbf-file",
    "exec",
    "query",
    "http-server",
    "build",
    "tui",
  ] {
    assert!(
      out.stdout.contains(command),
      "--help must mention {command}"
    );
  }
}

// 01.08. contract
#[test]
#[ignore]
fn _01_08_root_serves_the_web_ui_as_html() {
  let w = world();
  let s = w.start_server();
  let r = get(s.port, "/");
  assert_eq!(r.status, 200);
  assert_eq!(r.header("content-type"), Some("text/html; charset=utf-8"));
  assert_eq!(r.header("cache-control"), Some("public, max-age=3600"));
  assert!(r.text().contains("<html"), "the embedded ui must be served");
}

// 01.09. contract
#[test]
#[ignore]
fn _01_09_docs_serves_the_swagger_ui() {
  let w = world();
  let s = w.start_server();
  let r = get(s.port, "/docs");
  assert_eq!(r.status, 200);
  assert!(
    r.text().contains("swagger"),
    "the docs route must serve swagger ui"
  );
}

// 01.10. contract
#[test]
#[ignore]
fn _01_10_status_reports_both_services_available() {
  let w = world();
  let s = w.start_server();
  let r = get(s.port, "/status");
  assert_eq!(r.status, 200);
  let body = r.json();
  assert_eq!(body["is_ok"], true);
  assert_eq!(body["databases"][0]["text_to_address"], true);
  assert_eq!(body["databases"][0]["coordinates_to_address"], true);
  assert_eq!(
    body["databases"][0]["file"], "br.geolite",
    "status must name the base it opened"
  );
}

// 01.11. contract
#[test]
#[ignore]
fn _01_11_an_unknown_route_returns_not_found() {
  let w = world();
  let s = w.start_server();
  let r = get(s.port, "/definitely-not-a-route");
  assert_eq!(r.status, 404);
  assert_eq!(r.text(), r#"{"error":"not found"}"#);
}

// 01.12. contract
#[test]
#[ignore]
fn _01_12_a_non_get_method_on_a_known_route_returns_method_not_allowed() {
  let w = world();
  let s = w.start_server();
  for (method, path) in [
    ("POST", "/geocode"),
    ("POST", "/address"),
    ("PUT", "/status"),
    ("DELETE", "/"),
  ] {
    let r = request(s.port, method, path);
    assert_eq!(r.status, 405, "{method} {path}");
    assert_eq!(r.text(), r#"{"error":"method not allowed"}"#);
  }
}

// 01.13. contract
#[test]
#[ignore]
fn _01_13_a_non_get_method_on_an_unknown_route_returns_not_found() {
  let w = world();
  let s = w.start_server();
  assert_eq!(
    request(s.port, "POST", "/definitely-not-a-route").status,
    404
  );
}

// 01.14. contract
#[test]
#[ignore]
fn _01_14_options_on_a_known_route_returns_no_content_with_cors_preflight_headers() {
  let w = world();
  let s = w.start_server();
  for path in ["/geocode", "/address"] {
    let r = request(s.port, "OPTIONS", path);
    assert_eq!(r.status, 204, "{path}");
    assert_eq!(
      r.header("access-control-allow-methods"),
      Some("GET, OPTIONS"),
      "{path}"
    );
    assert_eq!(
      r.header("access-control-allow-headers"),
      Some("Content-Type, If-None-Match"),
      "{path}"
    );
    assert_eq!(r.header("content-length"), None, "{path}");
    assert!(r.body.is_empty(), "{path}");
  }
}

// 01.15. contract
#[test]
#[ignore]
fn _01_15_every_response_carries_the_cors_origin_header() {
  let w = world();
  let s = w.start_server();
  for path in [
    "/",
    "/docs",
    "/status",
    "/openapi.json",
    "/geocode",
    "/address",
    "/address?id=br.r1",
    "/nope",
  ] {
    assert_eq!(
      get(s.port, path).header("access-control-allow-origin"),
      Some("*"),
      "{path} is missing the cors header"
    );
  }
}

// 01.16. contract
#[test]
#[ignore]
fn _01_16_every_response_declares_its_length_and_never_chunks() {
  let w = world();
  let s = w.start_server();
  for path in [
    "/",
    "/docs",
    "/status",
    "/openapi.json",
    "/geocode",
    "/address",
    "/address?id=br.r1",
    "/nope",
  ] {
    let r = get(s.port, path);
    let declared: usize = r
      .header("content-length")
      .unwrap_or_else(|| panic!("{path} has no content-length"))
      .parse()
      .expect("content-length must be a number");
    assert_eq!(declared, r.body.len(), "{path} declared the wrong length");
    assert!(
      r.header("transfer-encoding").is_none(),
      "{path} must not chunk"
    );
  }
}

// 01.17. contract
#[test]
#[ignore]
fn _01_17_a_missing_query_param_returns_bad_request() {
  let w = world();
  let s = w.start_server();
  let r = get(s.port, "/geocode");
  assert_eq!(r.status, 400);
  assert_eq!(r.text(), r#"{"error":"missing query param: query"}"#);
}

// 01.18. contract: the web ui draws its map from the openstreetmap tiles, which ask for no api key
#[test]
#[ignore]
fn _01_18_the_web_ui_draws_the_map_from_openstreetmap_tiles() {
  let s = world().start_server();
  let page = get(s.port, "/").text();
  assert!(
    page.contains("https://tile.openstreetmap.org/{z}/{x}/{y}.png"),
    "the map must name its tiles"
  );
  assert!(
    !page.contains("cartocdn"),
    "the carto tiles ask for an api key"
  );
}

// 01.19. contract
#[test]
#[ignore]
fn _01_19_plus_and_percent_encoded_spaces_decode_identically() {
  let w = world();
  let s = w.start_server();
  let plus = get(s.port, &ask(ANY_TEXT).http_path().replace("%20", "+"));
  let percent = get(s.port, &ask(ANY_TEXT).http_path());
  assert_eq!(plus.status, 200);
  assert_eq!(
    plus.body, percent.body,
    "both encodings must decode to the same query"
  );
}

// 01.20. contract: the openapi skeleton — routes, methods, schema names — is exactly this
#[test]
#[ignore]
fn _01_20_the_openapi_spec_documents_exactly_these_routes_and_schemas() {
  let s = world().start_server();
  let r = get(s.port, "/openapi.json");
  assert_eq!(r.status, 200);
  let spec = r.json();

  assert_eq!(spec["openapi"], "3.1.0");
  assert_eq!(spec["info"]["title"], "geolite");
  assert_eq!(spec["info"]["version"], env!("CARGO_PKG_VERSION"));
  assert_eq!(spec["info"]["license"]["identifier"], "AGPL-3.0-only");

  let mut paths: Vec<&str> = spec["paths"]
    .as_object()
    .expect("paths must be an object")
    .keys()
    .map(String::as_str)
    .collect();
  paths.sort_unstable();
  assert_eq!(paths, ["/address", "/geocode", "/status"]);
  assert!(
    spec["paths"]["/geocode"]["get"].is_object(),
    "geocode is a GET"
  );
  assert!(
    spec["paths"]["/address"]["get"].is_object(),
    "address is a GET"
  );
  assert!(
    spec["paths"]["/status"]["get"].is_object(),
    "status is a GET"
  );

  let mut schemas: Vec<&str> = spec["components"]["schemas"]
    .as_object()
    .expect("schemas must be an object")
    .keys()
    .map(String::as_str)
    .collect();
  schemas.sort_unstable();
  assert_eq!(
    schemas,
    [
      "ApiError",
      "admin_level",
      "database_status",
      "house_number_scenario",
      "query_house_number",
      "query_match",
      "query_match_attributes",
      "query_output",
      "query_service",
      "status_output",
    ]
  );
}

// 01.21. contract: every http error body, byte for byte
#[test]
#[ignore]
fn _01_21_the_error_bodies_are_exactly_these() {
  let s = world().start_server();
  let query = encode(ANY_TEXT);
  let cases: Vec<(&str, &str, String)> = vec![
    ("GET", "missing_query", "/geocode".to_string()),
    ("GET", "missing_id", "/address".to_string()),
    ("GET", "invalid_id", "/address?id=abc".to_string()),
    (
      "GET",
      "unknown_address",
      "/address?id=xx.r59470".to_string(),
    ),
    (
      "GET",
      "unknown_route",
      "/definitely-not-a-route".to_string(),
    ),
    ("POST", "method_not_allowed", "/geocode".to_string()),
    (
      "GET",
      "invalid_bounding_wkt",
      format!(
        "/geocode?query={query}&bounding_wkt={}",
        encode("POINT(1 1)")
      ),
    ),
    (
      "GET",
      "invalid_last_admin_levels",
      format!("/geocode?query={query}&last_admin_levels=abc"),
    ),
    (
      "GET",
      "invalid_quality",
      format!("/geocode?query={query}&quality=5"),
    ),
    (
      "GET",
      "non_numeric_quality",
      format!("/geocode?query={query}&quality=abc"),
    ),
  ];

  let mut recorded = serde_json::Map::new();
  for (method, name, path) in cases {
    let r = request(s.port, method, &path);
    recorded.insert(
      name.to_string(),
      json!({ "status": r.status, "body": r.text() }),
    );
  }
  world().assert_exact(
    &Value::Object(recorded),
    &json!({
      "invalid_bounding_wkt": {
        "body": "{\"error\":\"bounding_wkt: must be a POLYGON or MULTIPOLYGON\"}",
        "status": 400,
      },
      "invalid_id": {
        "body": "{\"error\":\"id must be a country code and the osm elements of a path, e.g. br.r59470.r2931354.w255710390\"}",
        "status": 400,
      },
      "invalid_last_admin_levels": {
        "body": "{\"error\":\"last_admin_levels: invalid level 'abc'\"}",
        "status": 400,
      },
      "invalid_quality": {
        "body": "{\"error\":\"quality: must be between 0.0 and 1.0, got 5\"}",
        "status": 400,
      },
      "method_not_allowed": {
        "body": "{\"error\":\"method not allowed\"}",
        "status": 405,
      },
      "missing_id": {
        "body": "{\"error\":\"missing query param: id\"}",
        "status": 400,
      },
      "missing_query": {
        "body": "{\"error\":\"missing query param: query\"}",
        "status": 400,
      },
      "non_numeric_quality": {
        "body": "{\"error\":\"quality: not a number: invalid float literal\"}",
        "status": 400,
      },
      "unknown_address": {
        "body": "{\"error\":\"address not found\"}",
        "status": 404,
      },
      "unknown_route": {
        "body": "{\"error\":\"not found\"}",
        "status": 404,
      },
    }),
  );
}

// 01.22. contract: the cli and the http api read a coordinate with one rule; everything else is text
#[test]
#[ignore]
fn _01_22_the_input_is_a_coordinate_only_when_it_parses_as_lat_lon() {
  let w = world();
  let s = w.start_server();
  for (input, service) in [
    (" -23.970949 , -46.318730 ", "coordinates_to_address"),
    ("0,0", "coordinates_to_address"),
    ("91.0,0.0", "text_to_address"),
    ("-23.970949", "text_to_address"),
    ("1,2,3", "text_to_address"),
  ] {
    w.assert_both(&s, &ask(input), &json!({ "service": service }));
  }
}

// 01.23. contract: the post code is documented on every level and on the attributes
#[test]
#[ignore]
fn _01_23_the_response_schemas_document_the_post_code() {
  let s = world().start_server();
  let spec = get(s.port, "/openapi.json").json();
  for schema in ["admin_level", "query_match_attributes"] {
    assert!(
      spec["components"]["schemas"][schema]["properties"]["post_code"].is_object(),
      "{schema} must document post_code"
    );
  }
}

// 01.24. contract: the policy a server reads is the one of the country of each row, so a copy of
// the base relabelled as colombia reads the `#` prefix and the brazilian base does not
#[test]
#[ignore]
fn _01_24_the_http_server_reads_the_house_number_policy_of_the_country_of_the_row() {
  let w = world();
  let path = format!(
    "/geocode?query={}",
    encode("rua januario dos santos, santos #197")
  );

  let relabelled = w.world_copy("http_server_colombia");
  relabel_country(&relabelled, Some("CO"));
  let colombia = w.start_server_at(&relabelled);
  let read = get(colombia.port, &path).json();
  assert_eq!(
    first(&read)["house_number"],
    json!({
      "number": "197",
      "kind": "from_osm_data",
      "osm_node_ids": [NODE_OF_197],
      "meters_per_number": null,
    }),
  );

  let brazil = w.start_server();
  let unread = get(brazil.port, &path).json();
  assert!(
    first(&unread).get("house_number").is_none(),
    "brazil reads no number in '#197'"
  );
}

// 01.25. contract: the ways of a folded street are documented as a list of ids that only a fold
// carries
#[test]
#[ignore]
fn _01_25_the_response_schema_documents_the_merged_way_ids() {
  let s = world().start_server();
  let spec = get(s.port, "/openapi.json").json();
  let level = &spec["components"]["schemas"]["admin_level"];
  assert_eq!(
    level["properties"]["osm_merged_way_ids"]["items"]["type"],
    "integer"
  );
  assert_eq!(
    level["required"],
    json!(["level", "name"]),
    "the ways are optional"
  );
}

// 01.26. contract
#[test]
#[ignore]
fn _01_26_exec_help_lists_the_stages_in_pipeline_order() {
  let w = world();
  let out = w.geolite(&["exec", "--help"]);
  assert_eq!(out.status, 0);
  assert_in_order(
    &out.stdout,
    &[
      "extract-osm-pbf-blob-chunks",
      "extract-osm-pbf-header",
      "extract-osm-pbf-data",
      "extract-osm-admin-levels",
      "extract-osm-house-numbers",
      "index-admin-levels-hierarchy",
      "optimize-delete-isolated-admin-levels",
      "optimize-merge-admin-levels",
      "index-addresses",
      "index-coordinates",
      "optimize-delete-intermediary-data",
      "optimize-house-numbers",
      "optimize-sqlite-file",
    ],
  );
}

// 01.27. contract: the kinds a house number answers are an enum of the schema, so a client reads
// the four of them from the spec
#[test]
#[ignore]
fn _01_27_the_openapi_spec_names_the_four_kinds_of_a_house_number() {
  let s = world().start_server();
  let spec = get(s.port, "/openapi.json").json();
  assert_eq!(
    spec["components"]["schemas"]["house_number_scenario"]["enum"],
    json!(SCENARIOS)
  );
}

// 01.28. contract: a data path of two bases is answered as one: a text answers both countries,
// a coordinate answers the base of the country whose boundary holds the point and names it
// alone, `countries` narrows to one, a country without a base is refused, `/status` lists every
// base and the answer the bases it asked
#[test]
#[ignore]
fn _01_28_the_http_server_answers_over_every_base_of_the_data_path() {
  let w = world();
  let dir = w.world_copy("http_two_bases");
  w.copy_base_into(&dir, "ar");
  let s = w.start_server_at(&dir);

  let status = get(s.port, "/status").json();
  assert_eq!(status["is_ok"], true);
  assert_eq!(files_of(&status), ["ar/data.sqlite3", "br/data.sqlite3"]);

  let text = format!(
    "/geocode?query={}",
    encode("rua castro alves, embare, santos")
  );
  let answer = get(s.port, &text).json();
  assert_eq!(
    answer["databases"],
    json!([
      { "file": "ar/data.sqlite3", "text_to_address": true, "coordinates_to_address": true },
      { "file": "br/data.sqlite3", "text_to_address": true, "coordinates_to_address": true },
    ]),
    "the answer names every base it asked"
  );
  let both = countries_of(&answer);
  assert!(
    both.contains(&"AR".to_string()) && both.contains(&"BR".to_string()),
    "a text answers both countries: {both:?}"
  );
  let point = format!("/geocode?query={}", encode(ANY_POINT));
  let by_country = get(s.port, &point).json();
  assert_eq!(
    by_country["databases"],
    json!([{ "file": "br/data.sqlite3", "text_to_address": true, "coordinates_to_address": true }]),
    "a coordinate asks the base of its country alone"
  );
  let in_brazil = countries_of(&by_country);
  assert!(
    !in_brazil.is_empty() && in_brazil.iter().all(|iso| iso == "BR"),
    "a coordinate in brazil answers brazil alone: {in_brazil:?}"
  );
  let elsewhere = get(s.port, &format!("{point}&countries=ar")).json();
  assert_eq!(
    elsewhere["databases"],
    json!([]),
    "`countries=ar` holds no base for a point in brazil"
  );
  assert!(matches(&elsewhere).is_empty(), "{elsewhere}");
  let narrowed_answer = get(s.port, &format!("{text}&countries=ar")).json();
  assert_eq!(
    narrowed_answer["databases"],
    json!([{ "file": "ar/data.sqlite3", "text_to_address": true, "coordinates_to_address": true }]),
    "`countries=ar` asks argentina alone"
  );
  let narrowed = countries_of(&narrowed_answer);
  assert!(
    !narrowed.is_empty() && narrowed.iter().all(|iso| iso == "AR"),
    "`countries=ar` answers argentina alone: {narrowed:?}"
  );
  let refused = get(s.port, &format!("{text}&countries=xx"));
  assert_eq!(refused.status, 400);
  assert!(
    refused.text().contains("no base for 'xx'"),
    "{}",
    refused.text()
  );
  for (iso, country) in [("ar", "AR"), ("br", "BR")] {
    let answer = get(s.port, &format!("{text}&countries={iso}")).json();
    let top = first(&answer);
    let id = id_of(top);
    assert!(
      id.starts_with(&format!("{iso}.")),
      "the id names its base: {id}"
    );
    let record = record_of(s.port, top);
    assert_eq!(record["id"], top["id"]);
    assert_eq!(
      record["attributes"]["country_iso_3166_1_alpha_2_code"], country,
      "the prefix routes the record to its base"
    );
  }
}

// 01.29. contract: the origin of a house number is documented: the nodes an integer list that is
// always there, the metres per number a number that can be null
#[test]
#[ignore]
fn _01_29_the_response_schema_documents_the_origin_of_a_house_number() {
  let s = world().start_server();
  let spec = get(s.port, "/openapi.json").json();
  let number = &spec["components"]["schemas"]["query_house_number"];
  assert_eq!(
    number["properties"]["osm_node_ids"]["items"]["type"],
    "integer"
  );
  assert_eq!(
    number["properties"]["meters_per_number"]["type"],
    json!(["number", "null"])
  );
  assert_eq!(
    number["required"],
    json!(["number", "kind", "osm_node_ids"]),
    "the metres are the one key that can be null"
  );
}

// 01.30. contract: the cli narrows a question of a data path of two bases with `--countries`, its
// answer names the bases it asked, and a country without a base exits non-zero
#[test]
#[ignore]
fn _01_30_query_countries_narrows_the_cli_to_the_bases_named() {
  let w = world();
  let dir = w.world_copy("cli_two_bases");
  w.copy_base_into(&dir, "ar");
  let text = "rua castro alves, embare, santos";

  let both = w.geolite_in(&dir, &["query", text]);
  assert_eq!(both.status, 0, "{}", both.stderr);
  let both: Value = serde_json::from_str(&both.stdout).expect("the query must print json");
  assert_eq!(files_of(&both), ["ar/data.sqlite3", "br/data.sqlite3"]);

  let narrowed = w.geolite_in(&dir, &["query", "--countries", "ar", text]);
  assert_eq!(narrowed.status, 0, "{}", narrowed.stderr);
  let narrowed: Value = serde_json::from_str(&narrowed.stdout).expect("the query must print json");
  assert_eq!(
    narrowed["databases"],
    json!([{ "file": "ar/data.sqlite3", "text_to_address": true, "coordinates_to_address": true }]),
  );
  let isos: Vec<&str> = matches(&narrowed)
    .iter()
    .filter_map(|m| m["attributes"]["country_iso_3166_1_alpha_2_code"].as_str())
    .collect();
  assert!(
    !isos.is_empty() && isos.iter().all(|iso| *iso == "AR"),
    "`--countries ar` answers argentina alone: {isos:?}"
  );

  let refused = w.geolite_in(&dir, &["query", "--countries", "xx", text]);
  assert_ne!(refused.status, 0);
  assert!(
    refused.stderr.contains("no base for 'xx'"),
    "{}",
    refused.stderr
  );
}

// 01.31. contract: the full payload of a text query, compared whole
#[test]
#[ignore]
fn _01_31_the_text_query_matches_are_exactly_these() {
  // every match, whole and in order: the two ways of the street touch, one driven one way and the
  // other both ways, so the street answers once for each, and the id of a match is the path it took,
  // root to leaf
  let result = world().run(&[TEXT_QUERY]);
  world().assert_exact(
    &Value::Array(matches(&result).clone()),
    &json!([
      {
        "admin_levels": [
          {
            "level": 2,
            "name": "Brasil",
            "post_code": null,
            "osm_relation_id": 59470,
            "osm_way_id": null,
          },
          {
            "level": 4,
            "name": "São Paulo",
            "post_code": null,
            "osm_relation_id": 298204,
            "osm_way_id": null,
          },
          {
            "level": 8,
            "name": "Santos",
            "post_code": null,
            "osm_relation_id": 298442,
            "osm_way_id": null,
          },
          {
            "level": 10,
            "name": "Embaré",
            "post_code": null,
            "osm_relation_id": 4282882,
            "osm_way_id": null,
          },
          {
            "level": 12,
            "name": "Rua Castro Alves (sentido norte)",
            "post_code": null,
            "osm_relation_id": null,
            "osm_way_id": 729205713,
          },
        ],
        "attributes": {
          "country_iso_3166_1_alpha_2_code": "BR",
          "post_code": null,
        },
        "coordinates_distance_in_meters": null,
        "friendly_name": "Rua Castro Alves (sentido norte), Embaré, Santos, São Paulo, Brasil",
        "id": "br.r59470.r298204.r298442.r4282882.w729205713",
        "latitude": -23.9694,
        "longitude": -46.3175,
        "score": 89.96,
        "similarity": 1.0,
      },
      {
        "admin_levels": [
          {
            "level": 2,
            "name": "Brasil",
            "post_code": null,
            "osm_relation_id": 59470,
            "osm_way_id": null,
          },
          {
            "level": 4,
            "name": "São Paulo",
            "post_code": null,
            "osm_relation_id": 298204,
            "osm_way_id": null,
          },
          {
            "level": 8,
            "name": "Santos",
            "post_code": null,
            "osm_relation_id": 298442,
            "osm_way_id": null,
          },
          {
            "level": 10,
            "name": "Embaré",
            "post_code": null,
            "osm_relation_id": 4282882,
            "osm_way_id": null,
          },
          {
            "level": 12,
            "name": "Rua Castro Alves",
            "post_code": null,
            "osm_relation_id": null,
            "osm_way_id": 255710390,
          },
        ],
        "attributes": {
          "country_iso_3166_1_alpha_2_code": "BR",
          "post_code": null,
        },
        "coordinates_distance_in_meters": null,
        "friendly_name": "Rua Castro Alves, Embaré, Santos, São Paulo, Brasil",
        "id": "br.r59470.r298204.r298442.r4282882.w255710390",
        "latitude": -23.9716,
        "longitude": -46.3193,
        "score": 89.96,
        "similarity": 1.0,
      },
    ]),
  );
}

// 01.32. a multi-megabyte body stays identity-encoded
#[test]
#[ignore]
fn _01_32_a_multi_megabyte_response_stays_identity_encoded() {
  let w = world();
  let s = w.start_server();
  let answer = get(s.port, &format!("/geocode?query={}", encode(ANY_POINT))).json();
  let r = get(
    s.port,
    &format!("/address?id={}", encode(id_of(first(&answer)))),
  );
  assert_eq!(r.status, 200);
  assert!(
    r.body.len() > 32 * 1024,
    "expected a large body, got {} bytes",
    r.body.len()
  );
  assert!(
    r.header("transfer-encoding").is_none(),
    "the response must not be chunked"
  );
  assert_eq!(
    r.header("content-length")
      .and_then(|v| v.parse::<usize>().ok()),
    Some(r.body.len())
  );
}

// 02.00. dead case
#[test]
#[ignore]
fn _02_00_a_nonsense_query_returns_no_matches() {
  let w = world();
  let out = w.geolite(&["query", "zzzz qqqq wwww"]);
  assert_eq!(out.status, 0, "an empty result is not an error");
  let result: Value = serde_json::from_str(&out.stdout).expect("stdout must be json");
  assert!(matches(&result).is_empty());
}

// 02.01. dead case
#[test]
#[ignore]
fn _02_01_build_with_a_missing_source_exits_one() {
  let w = world();
  let out = w.geolite(&["build", "./does-not-exist.osm.pbf"]);
  assert_eq!(out.status, 1);
  assert!(
    out.stderr.contains("source file not found"),
    "stderr: {}",
    out.stderr
  );
}

// 02.02. dead case
#[test]
#[ignore]
fn _02_02_query_without_a_sqlite_exits_one() {
  let w = world();
  let missing = w.root.join("absent.sqlite3");
  let out = w.geolite(&["--sqlite-path", &missing.to_string_lossy(), "query", "x"]);
  assert_eq!(out.status, 1);
  assert!(
    out.stderr.contains("sqlite not found"),
    "stderr: {}",
    out.stderr
  );
}

// 02.03. dead case: without the index a text is refused and a coordinate still answers, as the
// http api does (03.02)
#[test]
#[ignore]
fn _02_03_query_without_a_tantivy_index_exits_one_for_text_and_answers_coordinates() {
  let w = world();
  let missing = w.root.join("absent.tantivy");
  for (input, status) in [(ANY_TEXT, 1), (ANY_POINT, 0)] {
    let out = w.geolite(&[
      "--sqlite-path",
      &w.sqlite_path.to_string_lossy(),
      "--index-path",
      &missing.to_string_lossy(),
      "query",
      input,
    ]);
    assert_eq!(out.status, status, "input {input:?}: {}", out.stderr);
    assert_eq!(
      out.stderr.contains("tantivy index not found"),
      status == 1,
      "input {input:?}, stderr: {}",
      out.stderr
    );
  }
}

// 02.04. dead case
#[test]
#[ignore]
fn _02_04_an_out_of_range_min_quality_is_rejected_by_clap() {
  let w = world();
  let out = w.geolite(&["query", ANY_TEXT, "--min-quality", "2"]);
  assert_eq!(out.status, 2);
  assert!(
    out.stderr.contains("between 0.0 and 1.0"),
    "stderr: {}",
    out.stderr
  );
}

// 02.05. dead case
#[test]
#[ignore]
fn _02_05_a_non_area_bounding_wkt_is_rejected_by_clap() {
  let w = world();
  let out = w.geolite(&["query", ANY_TEXT, "--bounding-wkt", "POINT(1 1)"]);
  assert_eq!(out.status, 2);
  assert!(
    out.stderr.to_lowercase().contains("polygon"),
    "stderr: {}",
    out.stderr
  );
}

// 02.07. dead case
#[test]
#[ignore]
fn _02_07_an_unknown_subcommand_exits_two() {
  let w = world();
  assert_eq!(w.geolite(&["definitely-not-a-command"]).status, 2);
}

// 02.09. dead case
#[test]
#[ignore]
fn _02_09_a_non_area_bounding_wkt_returns_bad_request() {
  let w = world();
  let s = w.start_server();
  let path = format!(
    "/geocode?query={}&bounding_wkt={}",
    encode(ANY_TEXT),
    encode("POINT(1 1)")
  );
  assert_eq!(get(s.port, &path).status, 400);
}

// 02.10. dead case
#[test]
#[ignore]
fn _02_10_an_invalid_last_admin_levels_returns_bad_request() {
  let w = world();
  let s = w.start_server();
  let path = format!("/geocode?query={}&last_admin_levels=abc", encode(ANY_TEXT));
  assert_eq!(get(s.port, &path).status, 400);
}

// 02.11. dead case: http rejects an out-of-range quality with the rule the cli applies
#[test]
#[ignore]
fn _02_11_an_out_of_range_quality_returns_bad_request() {
  let w = world();
  let s = w.start_server();
  let path = format!("{}&quality=5", ask(ANY_TEXT).http_path());
  let r = get(s.port, &path);
  assert_eq!(r.status, 400, "body: {}", r.text());
  assert_eq!(
    r.json()["error"],
    "quality: must be between 0.0 and 1.0, got 5"
  );
}

// 02.12. dead case
#[test]
#[ignore]
fn _02_12_a_level_outside_the_scale_in_last_admin_levels_returns_bad_request() {
  let w = world();
  let s = w.start_server();
  let path = format!("/geocode?query={}&last_admin_levels=8,11", encode(ANY_TEXT));
  let r = get(s.port, &path);
  assert_eq!(r.status, 400, "body: {}", r.text());
  assert_eq!(
    r.json()["error"],
    "last_admin_levels: level 11 is not supported"
  );
}

// 02.13. dead case
#[test]
#[ignore]
fn _02_13_a_level_outside_the_scale_in_last_admin_levels_is_rejected_by_clap() {
  let w = world();
  let out = w.geolite(&["query", ANY_TEXT, "--last-admin-levels", "8,11"]);
  assert_eq!(out.status, 2);
  assert!(
    out.stderr.contains("level 11 is not supported"),
    "stderr: {}",
    out.stderr
  );
}

// 02.14. dead case
#[test]
#[ignore]
fn _02_14_an_unparsable_bounding_wkt_is_rejected_by_clap() {
  let out = world().geolite(&["query", ANY_TEXT, "--bounding-wkt", UNPARSABLE_WKT]);
  assert_eq!(out.status, 2);
  assert!(
    out.stderr.contains("bounding_wkt: invalid wkt"),
    "stderr: {}",
    out.stderr
  );
}

// 02.15. dead case
#[test]
#[ignore]
fn _02_15_an_unparsable_bounding_wkt_returns_bad_request() {
  let s = world().start_server();
  let path = format!(
    "/geocode?query={}&bounding_wkt={}",
    encode(ANY_TEXT),
    encode(UNPARSABLE_WKT)
  );
  let r = get(s.port, &path);
  assert_eq!(r.status, 400);
  assert!(
    r.text().contains("bounding_wkt: invalid wkt"),
    "body: {}",
    r.text()
  );
}

// 02.16. dead case
#[test]
#[ignore]
fn _02_16_a_malformed_percent_escape_decodes_as_a_literal() {
  let w = world();
  let s = w.start_server();
  let broken = get(s.port, "/geocode?query=rua%20castro%20alves%zz");
  assert_eq!(broken.status, 200);
  assert_eq!(
    first(&broken.json())["admin_levels"]
      .as_array()
      .and_then(|levels| levels.last())
      .and_then(|leaf| leaf["name"].as_str()),
    Some("Rua Castro Alves"),
  );

  let accented = get(s.port, "/geocode?query=embar%C3%A9");
  assert_eq!(accented.status, 200);
  assert!(
    !matches(&accented.json()).is_empty(),
    "a percent-encoded accented name finds its area"
  );
}

// 02.17. dead case: both surfaces tolerate the spaces around a level, and each refuses an empty
// list in its own words — clap reads value by value, the server reads the whole list
#[test]
#[ignore]
fn _02_17_last_admin_levels_tolerates_spaces_and_refuses_an_empty_list() {
  let w = world();
  assert_eq!(
    w.geolite(&["query", ANY_TEXT, "--last-admin-levels", "8, 10"])
      .status,
    0
  );
  let empty = w.geolite(&["query", ANY_TEXT, "--last-admin-levels", ""]);
  assert_eq!(empty.status, 2);
  assert!(
    empty.stderr.contains("is not a level number"),
    "stderr: {}",
    empty.stderr
  );

  let s = w.start_server();
  let query = encode(ANY_TEXT);
  assert_eq!(
    get(
      s.port,
      &format!("/geocode?query={query}&last_admin_levels=8,%2010")
    )
    .status,
    200
  );
  let refused = get(
    s.port,
    &format!("/geocode?query={query}&last_admin_levels="),
  );
  assert_eq!(refused.status, 400);
  assert!(
    refused.text().contains("comma-separated"),
    "body: {}",
    refused.text()
  );
}

// 02.18. dead case
#[test]
#[ignore]
fn _02_18_the_old_group_subcommands_exit_two() {
  let w = world();
  for old in ["extract", "index", "optimize"] {
    assert_eq!(w.geolite(&[old]).status, 2, "{old}");
  }
}

// 02.19. dead case: an invalid friendly name format names its fault, the same on both surfaces
#[test]
#[ignore]
fn _02_19_an_invalid_friendly_name_format_names_its_fault_on_both_surfaces() {
  let w = world();
  let s = w.start_server();
  for (format, fault) in [
    (
      "{foo}",
      "friendly_name_format: unknown field 'foo' (expected 'admin_level_<N>_name' or 'house_number')",
    ),
    (
      "{admin_level_x_name}",
      "friendly_name_format: invalid admin level 'x' (expected an integer 0-255)",
    ),
    (
      "{admin_level_999_name}",
      "friendly_name_format: invalid admin level '999' (expected an integer 0-255)",
    ),
    (
      "{admin_level_2_name",
      "friendly_name_format: unterminated placeholder (missing closing '}')",
    ),
  ] {
    let out = w.geolite(&["query", ANY_TEXT, "--friendly-name-format", format]);
    assert_eq!(out.status, 2, "{format}: stderr: {}", out.stderr);
    assert!(
      out.stderr.contains(fault),
      "{format}: stderr: {}",
      out.stderr
    );

    let r = get(
      s.port,
      &ask(ANY_TEXT).friendly_name_format(format).http_path(),
    );
    assert_eq!(r.status, 400, "{format}: body: {}", r.text());
    assert_eq!(r.json()["error"], fault, "{format}");
  }
}

// 02.20. dead case: the tui asks for a build when there is no data, whether the database is
// missing or holds no hierarchy
#[test]
#[ignore]
fn _02_20_the_tui_asks_for_a_build_when_there_is_no_data() {
  let w = world();
  let without_database = w.scratch("tui_no_database");
  let without_hierarchy = extracted(w, "tui_no_hierarchy", "2", &[]);
  for dir in [without_database.as_path(), without_hierarchy.dir.as_path()] {
    let out = w.geolite_in(dir, &["tui"]);
    assert_eq!(out.status, 1, "{}: stderr: {}", dir.display(), out.stderr);
    assert!(
      out
        .stderr
        .contains("first you need to build the data using geolite build"),
      "{}: stderr: {}",
      dir.display(),
      out.stderr
    );
  }
}

// 02.21. dead case: the stage that indexes the addresses was renamed, and the name it had is no
// stage any more
#[test]
#[ignore]
fn _02_21_the_stage_name_before_the_rename_is_refused() {
  let w = world();
  let out = w.geolite(&["exec", "index-user-friendly-name"]);
  assert_eq!(out.status, 2, "stderr: {}", out.stderr);
  assert!(
    !w.geolite(&["exec", "--help"])
      .stdout
      .contains("user-friendly-name"),
    "the help must not list the old name"
  );
}

// 02.22. dead case: without the search index both surfaces name the stage that builds it
#[test]
#[ignore]
fn _02_22_a_missing_index_names_the_stage_that_builds_it() {
  let stage = "`geolite exec index-addresses";
  let w = world();
  let missing = w.root.join("absent.tantivy");
  let out = w.geolite(&[
    "--sqlite-path",
    &w.sqlite_path.to_string_lossy(),
    "--index-path",
    &missing.to_string_lossy(),
    "query",
    ANY_TEXT,
  ]);
  assert!(out.stderr.contains(stage), "stderr: {}", out.stderr);

  let s = w.start_degraded_server();
  let _ = get(s.port, "/status"); // make sure the warning is flushed before reading
  assert!(s.stderr().contains(stage), "stderr: {}", s.stderr());
}

// 02.23. a reader never writes beside a base: the server, the tui and a query open it immutable, and
// no `-wal` or `-shm` appears beside one in wal mode, the mode in which another reader leaves them
#[test]
#[ignore]
fn _02_23_the_readers_leave_no_wal_or_shm_beside_the_bases() {
  let w = world();
  let dir = w.world_copy("immutable_readers");
  let folder = dir.join("br");
  rusqlite::Connection::open(folder.join("data.sqlite3"))
    .expect("failed to open the copy for writing")
    .pragma_update(None, "journal_mode", "WAL")
    .expect("failed to put the copy in wal mode");
  let assert_no_journal = |reader: &str| {
    let journals: Vec<String> = std::fs::read_dir(&folder)
      .expect("failed to list the folder of the base")
      .flatten()
      .map(|entry| entry.file_name().to_string_lossy().into_owned())
      .filter(|name| name.ends_with("-wal") || name.ends_with("-shm"))
      .collect();
    assert!(
      journals.is_empty(),
      "{reader} left files beside the base: {journals:?}"
    );
  };
  assert_no_journal("the copy itself");

  let queried = w.geolite_in(&dir, &["query", "rua euclides da cunha"]);
  assert_eq!(queried.status, 0, "{}", queried.stderr);
  assert_no_journal("the query");

  let listed = w.geolite_in(&dir, &["tui"]);
  assert_eq!(listed.status, 0, "{}", listed.stderr);
  assert_no_journal("the tui");

  let s = w.start_server_at(&dir);
  let answered = get(s.port, &ask("rua euclides da cunha").http_path());
  assert_eq!(answered.status, 200);
  assert_no_journal("the running server");
}

// 02.24. what a build leaves behind is one read-only file per country and nothing else: the base
// carries no write bit, no folder, no osm_data and no catalog survive beside it, and the build
// said so
#[test]
#[ignore]
fn _02_24_the_build_seals_what_it_leaves_in_the_data_path() {
  use std::os::unix::fs::PermissionsExt;

  let w = world();
  assert!(
    plain(&w.build_stdout).contains("sealed br.geolite — read-only"),
    "{}",
    w.build_stdout
  );
  let mode = std::fs::metadata(&w.sqlite_path)
    .unwrap_or_else(|e| panic!("failed to stat {}: {e}", w.sqlite_path.display()))
    .permissions()
    .mode();
  assert_eq!(mode & 0o222, 0, "the base is writable: {mode:o}");
  let mut left: Vec<String> = std::fs::read_dir(&w.data_path)
    .expect("failed to list the data path")
    .flatten()
    .map(|entry| entry.file_name().to_string_lossy().into_owned())
    .collect();
  left.sort();
  assert_eq!(
    left,
    ["br.geolite"],
    "the build leaves one file per country and nothing else"
  );
}

// 02.25. dead case: the country of a base is its name, so a base named after no country is refused
// instead of answered without the kinds of its streets
#[test]
#[ignore]
fn _02_25_a_base_whose_name_says_no_country_is_refused() {
  let w = world();
  let renamed = w.world_copy("base_named_after_no_country").join("mine");
  std::fs::rename(renamed.with_file_name("br"), &renamed).expect("failed to rename the base");
  let sqlite = renamed.join("data.sqlite3");
  for args in [["query", ANY_TEXT].as_slice(), ["tui"].as_slice()] {
    let mut full = vec!["--sqlite-path", sqlite.to_str().expect("a utf-8 path")];
    full.extend_from_slice(args);
    let out = w.geolite(&full);
    assert_eq!(out.status, 1, "{args:?}: {}", out.stdout);
    assert!(
      out.stderr.contains("says no country"),
      "{args:?}: {}",
      out.stderr
    );
  }
}

// 03.00. degraded mode
#[test]
#[ignore]
fn _03_00_status_reports_service_unavailable_without_an_index() {
  let w = world();
  let s = w.start_degraded_server();
  let r = get(s.port, "/status");
  assert_eq!(r.status, 503);
  let body = r.json();
  assert_eq!(body["is_ok"], false);
  assert_eq!(body["databases"][0]["text_to_address"], false);
  assert_eq!(body["databases"][0]["coordinates_to_address"], true);
}

// 03.01. degraded mode
#[test]
#[ignore]
fn _03_01_a_text_query_is_unavailable_without_an_index() {
  let w = world();
  let s = w.start_degraded_server();
  let r = get(s.port, &ask(ANY_TEXT).http_path());
  assert_eq!(r.status, 503);
  assert_eq!(
    r.text(),
    r#"{"error":"text_to_address service unavailable"}"#
  );
}

// 03.02. degraded mode
#[test]
#[ignore]
fn _03_02_a_coordinate_query_still_works_without_an_index() {
  let w = world();
  let s = w.start_degraded_server();
  let r = get(s.port, &ask(ANY_POINT).http_path());
  assert_eq!(r.status, 200);
  let body = r.json();
  assert_eq!(body["service"], "coordinates_to_address");
  assert!(!body["matches"].as_array().expect("matches").is_empty());
}

// 03.03. degraded mode
#[test]
#[ignore]
fn _03_03_the_static_routes_still_serve_without_an_index() {
  let w = world();
  let s = w.start_degraded_server();
  for path in ["/", "/docs", "/openapi.json"] {
    assert_eq!(get(s.port, path).status, 200, "{path} must still serve");
  }
}

// 03.04. degraded mode
#[test]
#[ignore]
fn _03_04_a_degraded_boot_warns_on_stderr() {
  let w = world();
  let s = w.start_degraded_server();
  let _ = get(s.port, "/status"); // make sure the warning is flushed before reading
  assert!(
    s.stderr().contains("tantivy index not found at"),
    "expected a warning, got: {}",
    s.stderr()
  );
}

// 03.05. degraded mode: the 503 follows the same reading of the input as the dispatch
#[test]
#[ignore]
fn _03_05_an_out_of_range_coordinate_is_a_text_query_and_is_unavailable_without_an_index() {
  let w = world();
  let s = w.start_degraded_server();
  for (input, status) in [("91.0,0.0", 503), (" -23.970949 , -46.318730 ", 200)] {
    assert_eq!(
      get(s.port, &ask(input).http_path()).status,
      status,
      "input {input:?}"
    );
  }
}

// 04.00. precision guarantee: streets have no distance cap; only --min-quality removes a far match
#[test]
#[ignore]
fn _04_00_distant_coordinates_still_resolve_because_streets_have_no_distance_cap() {
  let far = world().run(&["-24.103,-46.36"]);
  let distance = first(&far)["coordinates_distance_in_meters"]
    .as_u64()
    .expect("a coordinate match must report a distance");
  let floor = 10_000;
  assert!(
    distance > floor,
    "expected a very distant way, got {distance} m"
  );

  let filtered = world().run(&["-24.103,-46.36", "--min-quality", "0.5"]);
  assert!(
    matches(&filtered).is_empty(),
    "a quality floor must drop matches that far away"
  );
}

// 05.00. regression guard: the id is the path an answer took, the country of its base, the osm
// element of every level from the root to the leaf and the number answered, never an insert-order
// rowid, and the same query answers the same ids twice
#[test]
#[ignore]
fn _05_00_match_id_names_the_path_and_repeats_across_runs() {
  let result = world().run(&[ANY_POINT]);
  let ids: Vec<String> = matches(&result)
    .iter()
    .map(|m| {
      let id = id_of(m).to_string();
      let mut segments = id.split('.');
      assert_eq!(
        segments.next(),
        Some("br"),
        "the country of the base first: {id}"
      );
      let mut elements: Vec<String> = segments.map(str::to_string).collect();
      if let Some(number) = m["house_number"]["number"].as_str() {
        assert_eq!(
          elements.pop().as_deref(),
          Some(format!("n{number}").as_str()),
          "the number answered comes after the leaf: {id}"
        );
      }
      let ladder: Vec<String> = m["admin_levels"]
        .as_array()
        .expect("admin_levels must be an array")
        .iter()
        .map(|level| {
          match (
            level["osm_relation_id"].as_u64(),
            level["osm_way_id"].as_u64(),
          ) {
            (Some(relation), _) => format!("r{relation}"),
            (None, Some(way)) => format!("w{way}"),
            (None, None) => panic!("a level names its osm element: {level}"),
          }
        })
        .collect();
      assert!(
        !ladder.is_empty(),
        "a match must carry at least one admin level"
      );
      assert_eq!(elements.last(), ladder.last(), "the leaf comes last: {id}");
      let (mut elements, mut ladder) = (elements, ladder);
      elements.sort_unstable();
      ladder.sort_unstable();
      assert_eq!(
        elements, ladder,
        "one element per level of the ladder: {id}"
      );
      id
    })
    .collect();
  let mut unique = ids.clone();
  unique.sort_unstable();
  unique.dedup();
  assert_eq!(unique.len(), ids.len(), "one id per answer");

  let again: Vec<String> = matches(&world().run(&[ANY_POINT]))
    .iter()
    .map(|m| m["id"].as_str().expect("id must be a string").to_string())
    .collect();
  assert_eq!(again, ids, "the same question answers the same ids");
}
