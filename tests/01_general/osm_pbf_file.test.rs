use std::path::Path;
use std::time::{Duration, Instant};

use crate::common::harness::{open_scratch, open_sqlite_at, output, plain, query_at, world};
use crate::common::query::first;
use crate::common::stub::{self, failure};
use crate::extract::{REGENERATE, extracted, stage};
use crate::general::world;

const INDEX: &str = r#"{"features":[
  {"properties":{"id":"alpha","name":"Alpha","urls":{"pbf":"{base}/alpha.osm.pbf"}}},
  {"properties":{"id":"beta","name":"Beta"}}
]}"#;

const INDEX_WITH_GAMMA: &str = r#"{"features":[
  {"properties":{"id":"alpha","name":"Alpha","urls":{"pbf":"{base}/alpha.osm.pbf"}}},
  {"properties":{"id":"beta","name":"Beta"}},
  {"properties":{"id":"gamma","name":"Gamma","urls":{"pbf":"{base}/gamma.osm.pbf"}}}
]}"#;

const INDEX_WITH_COVERAGE: &str = r#"{"features":[
  {"properties":{"id":"alpha","name":"Alpha","urls":{"pbf":"{base}/alpha.osm.pbf"}},"geometry":{"type":"MultiPolygon","coordinates":[[[[1,42],[2,42],[2,43],[1,43],[1,42]]]]}},
  {"properties":{"id":"beta","name":"Beta"}}
]}"#;

struct row {
  id: i64,
  origin: u8,
  origin_id: Option<String>,
  origin_name: Option<String>,
  url: Option<String>,
  path: Option<String>,
}

fn ledger(conn: &rusqlite::Connection) -> Vec<row> {
  conn
    .prepare("SELECT id, origin, origin_id, origin_name, url, path FROM osm_pbf_files ORDER BY id")
    .expect("failed to prepare the ledger query")
    .query_map([], |r| {
      Ok(row {
        id: r.get(0)?,
        origin: r.get(1)?,
        origin_id: r.get(2)?,
        origin_name: r.get(3)?,
        url: r.get(4)?,
        path: r.get(5)?,
      })
    })
    .expect("failed to read the ledger")
    .collect::<Result<Vec<_>, _>>()
    .expect("failed to collect the ledger")
}

fn count(conn: &rusqlite::Connection, sql: &str) -> i64 {
  conn
    .query_row(sql, [], |r| r.get(0))
    .expect("failed to count")
}

fn index_exists(conn: &rusqlite::Connection, name: &str) -> bool {
  count(
    conn,
    &format!("SELECT COUNT(*) FROM sqlite_master WHERE type = 'index' AND name = '{name}'"),
  ) == 1
}

fn fixture_bytes(w: &world) -> Vec<u8> {
  std::fs::read(&w.pbf).expect("failed to read the fixture")
}

fn database(dir: &Path) -> rusqlite::Connection {
  open_scratch(dir)
}

fn joined(dir: &Path, name: &str) -> String {
  dir.join(name).to_string_lossy().into_owned()
}

fn coverage(conn: &rusqlite::Connection, origin_id: &str) -> Option<String> {
  conn
    .query_row(
      "SELECT origin_wkt FROM osm_pbf_files WHERE origin_id = ?1",
      [origin_id],
      |r| r.get::<_, Option<Vec<u8>>>(0),
    )
    .expect("failed to read the coverage")
    .map(|bytes| String::from_utf8(bytes).expect("the coverage is utf-8"))
}

fn ls(w: &world, dir: &Path, endpoint: &str) -> output {
  let out = w.geolite_in(
    dir,
    &["osm-pbf-file", "--ls-endpoint", endpoint, "ls", "geofabrik"],
  );
  assert_eq!(out.status, 0, "ls failed:\n{}", out.stderr);
  out
}

fn download(w: &world, dir: &Path, endpoint: &str, input: &str) -> output {
  let out = w.geolite_in(
    dir,
    &[
      "--threads",
      "1",
      "osm-pbf-file",
      "--ls-endpoint",
      endpoint,
      "download",
      input,
    ],
  );
  assert_eq!(out.status, 0, "download {input} failed:\n{}", out.stderr);
  out
}

fn download_columns(conn: &rusqlite::Connection, filter: &str) -> (i64, String) {
  conn
    .query_row(
      &format!("SELECT size_bytes, md5 FROM osm_pbf_files WHERE {filter}"),
      [],
      |r| Ok((r.get(0)?, r.get(1)?)),
    )
    .expect("failed to read the download columns")
}

// 00. the ledger of a source run stage by stage, read before the end of a build deletes it
#[test]
#[ignore]
fn _00_the_ledger_row_of_a_local_build_has_a_local_path_origin() {
  let w = world();
  let s = crate::street_merge::resolved(w, "ledger_of_a_local_source");
  let conn = s.ledger();
  let rows = ledger(&conn);
  assert_eq!(
    rows.len(),
    1,
    "a single-file build writes a single ledger row"
  );
  let file = &rows[0];
  assert_eq!(file.origin, 0);
  assert_eq!(file.origin_id, None);
  assert_eq!(file.origin_name.as_deref(), Some("brazil.osm.pbf"));
  assert_eq!(file.url, None);
  assert_eq!(
    file.path.as_deref(),
    Some(s.dir.join("brazil.osm.pbf").to_string_lossy().as_ref())
  );

  let (program, nodes, ways, relations, houses): (Option<String>, i64, i64, i64, i64) = conn
    .query_row(
      "SELECT osm_header_writingprogram, node_count, way_count, relation_count, house_numbers_count FROM osm_pbf_files",
      [],
      |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
    )
    .expect("failed to read the ledger columns");
  assert!(
    program.is_some(),
    "the header stage must fill osm_header_writingprogram"
  );
  assert!(
    nodes > 0 && ways > 0 && relations > 0,
    "the osm-data stage must fill the counts"
  );
  assert_eq!(houses, count(&conn, "SELECT COUNT(*) FROM house_numbers"));
  // the ledger counts what the source brought, before the fold of the streets shrank the table
  assert_eq!(
    count(&conn, "SELECT admin_levels_count FROM osm_pbf_files"),
    1 + 27 + 12 + 63 + crate::street_merge::STREETS,
    "{REGENERATE}"
  );
  assert_eq!(count(&conn, "PRAGMA user_version"), 5);
}

// 01. schema version
#[test]
#[ignore]
fn _01_a_write_command_refuses_a_database_stamped_with_another_schema_version() {
  let w = world();
  let dir = w.scratch("foreign_version_write");
  w.copy_base_into(&dir, "br");
  {
    let conn = rusqlite::Connection::open(dir.join("br/data.sqlite3")).expect("failed to open");
    conn
      .pragma_update(None, "user_version", 1)
      .expect("failed to stamp user_version");
  }
  let out = w.geolite_in(&dir, &["exec", "index-addresses"]);
  assert_ne!(
    out.status, 0,
    "a write command must refuse the base:\n{}",
    out.stdout
  );
  assert!(
    out.stderr.contains("incompatible schema version")
      && out.stderr.contains("found 1, expected 5"),
    "stderr: {}",
    out.stderr
  );
}

// 02. schema version
#[test]
#[ignore]
fn _02_query_still_answers_on_a_database_stamped_with_another_schema_version() {
  let w = world();
  let dir = w.scratch("foreign_version_query");
  w.copy_base_into(&dir, "br");
  {
    let conn = rusqlite::Connection::open(dir.join("br/data.sqlite3")).expect("failed to open");
    conn
      .pragma_update(None, "user_version", 1)
      .expect("failed to stamp user_version");
  }
  let out = w.geolite_in(
    &dir,
    &[
      "--sqlite-path",
      &dir.join("br/data.sqlite3").to_string_lossy(),
      "--index-path",
      &dir.join("br/index.tantivy").to_string_lossy(),
      "query",
      "rua",
    ],
  );
  assert_eq!(
    out.status, 0,
    "query must ignore the schema version:\n{}",
    out.stderr
  );
  let json: serde_json::Value =
    serde_json::from_str(&out.stdout).expect("query printed invalid json");
  assert!(
    !json["matches"].as_array().expect("matches").is_empty(),
    "the stamped copy still answers"
  );
}

// 03. ls local
#[test]
#[ignore]
fn _03_ls_local_lists_the_pbf_files_without_creating_a_database() {
  let w = world();
  let dir = w.scratch("ls_local");
  std::fs::copy(&w.pbf, dir.join("brazil.osm.pbf")).expect("failed to copy the fixture");
  let size = std::fs::metadata(&w.pbf).expect("fixture metadata").len();

  let out = w.geolite_in(&dir, &["osm-pbf-file", "ls", "local"]);
  assert_eq!(out.status, 0, "stderr: {}", out.stderr);
  assert!(
    out.stdout.contains("brazil.osm.pbf"),
    "stdout: {}",
    out.stdout
  );
  assert!(
    out.stdout.contains(&format!("{size} bytes")),
    "stdout: {}",
    out.stdout
  );

  let mut left: Vec<String> = std::fs::read_dir(&dir)
    .expect("failed to list the scratch dir")
    .flatten()
    .map(|e| e.file_name().to_string_lossy().into_owned())
    .collect();
  left.sort();
  assert_eq!(
    left,
    vec!["brazil.osm.pbf".to_string()],
    "ls local must not create a database"
  );
}

// 04. ls geofabrik
#[test]
#[ignore]
fn _04_ls_geofabrik_caches_the_index_and_answers_from_the_cache_when_the_endpoint_is_down() {
  let w = world();
  let dir = w.scratch("ls_geofabrik_cache");
  let mut s = stub::start(INDEX, vec![]);
  let endpoint = s.url("/index.json");

  let out = w.geolite_in(
    &dir,
    &[
      "osm-pbf-file",
      "--ls-endpoint",
      &endpoint,
      "ls",
      "geofabrik",
    ],
  );
  assert_eq!(out.status, 0, "stderr: {}", out.stderr);
  assert!(
    out.stdout.contains("alpha") && out.stdout.contains("beta"),
    "stdout: {}",
    out.stdout
  );
  let rows = ledger(&database(&dir));
  assert_eq!(rows.len(), 2);
  let alpha = rows
    .iter()
    .find(|r| r.origin_id.as_deref() == Some("alpha"))
    .expect("alpha row");
  let beta = rows
    .iter()
    .find(|r| r.origin_id.as_deref() == Some("beta"))
    .expect("beta row");
  assert_eq!(
    (alpha.origin, alpha.origin_name.as_deref()),
    (1, Some("Alpha"))
  );
  assert_eq!(alpha.url.as_deref(), Some(s.url("/alpha.osm.pbf").as_str()));
  assert_eq!((beta.origin, beta.url.as_deref()), (1, Some("-")));

  s.stop();
  let cached = w.geolite_in(
    &dir,
    &[
      "osm-pbf-file",
      "--ls-endpoint",
      "http://127.0.0.1:1/unused.json",
      "ls",
      "geofabrik",
    ],
  );
  assert_eq!(
    cached.status, 0,
    "the cache must answer without the endpoint:\n{}",
    cached.stderr
  );
  assert_eq!(cached.stdout, out.stdout);
}

// 05. ls geofabrik
#[test]
#[ignore]
fn _05_ls_geofabrik_with_recreate_cache_refetches_the_index() {
  let w = world();
  let dir = w.scratch("ls_geofabrik_recreate");
  let first = stub::start(INDEX, vec![]);
  let out = w.geolite_in(
    &dir,
    &[
      "osm-pbf-file",
      "--ls-endpoint",
      &first.url("/index.json"),
      "ls",
      "geofabrik",
    ],
  );
  assert_eq!(out.status, 0, "stderr: {}", out.stderr);
  assert!(!out.stdout.contains("gamma"));

  let second = stub::start(INDEX_WITH_GAMMA, vec![]);
  let endpoint = second.url("/index.json");
  let stale = w.geolite_in(
    &dir,
    &[
      "osm-pbf-file",
      "--ls-endpoint",
      &endpoint,
      "ls",
      "geofabrik",
    ],
  );
  assert_eq!(stale.status, 0, "stderr: {}", stale.stderr);
  assert!(
    !stale.stdout.contains("gamma"),
    "without --recreate-cache the cache wins"
  );

  let fresh = w.geolite_in(
    &dir,
    &[
      "osm-pbf-file",
      "--ls-endpoint",
      &endpoint,
      "ls",
      "geofabrik",
      "--recreate-cache",
    ],
  );
  assert_eq!(fresh.status, 0, "stderr: {}", fresh.stderr);
  assert!(fresh.stdout.contains("gamma"), "stdout: {}", fresh.stdout);
}

// 06. download
#[test]
#[ignore]
fn _06_download_by_geofabrik_id_records_a_geofabrik_origin_with_its_path() {
  let w = world();
  let dir = w.scratch("download_by_id");
  let bytes = fixture_bytes(w);
  let s = stub::start(INDEX, vec![("alpha.osm.pbf", bytes.clone())]);
  download(w, &dir, &s.url("/index.json"), "alpha");

  assert_eq!(
    std::fs::read(dir.join("alpha.osm.pbf")).expect("the download must exist"),
    bytes
  );
  let conn = database(&dir);
  let rows = ledger(&conn);
  let alpha = rows
    .iter()
    .find(|r| r.origin_id.as_deref() == Some("alpha"))
    .expect("alpha row");
  assert_eq!(alpha.origin, 1);
  assert_eq!(alpha.origin_name.as_deref(), Some("Alpha"));
  assert_eq!(alpha.url.as_deref(), Some(s.url("/alpha.osm.pbf").as_str()));
  assert_eq!(
    alpha.path.as_deref(),
    Some(joined(&dir, "alpha.osm.pbf").as_str())
  );
  let (size, md5) = download_columns(&conn, "origin_id = 'alpha'");
  assert_eq!(size as usize, bytes.len());
  assert_eq!(md5, format!("{:x}", md5::compute(&bytes)));
  assert!(index_exists(&conn, "osm_pbf_files_search_by_url"));
}

// 07. download
#[test]
#[ignore]
fn _07_download_by_url_records_a_url_origin_that_the_next_ls_promotes_to_geofabrik() {
  let w = world();
  let dir = w.scratch("download_by_url");
  let s = stub::start(INDEX, vec![("alpha.osm.pbf", fixture_bytes(w))]);
  let url = s.url("/alpha.osm.pbf");
  download(w, &dir, &s.url("/index.json"), &url);

  let before = ledger(&database(&dir));
  assert_eq!(before.len(), 1);
  assert_eq!(before[0].origin, 2);
  assert_eq!(before[0].origin_id, None);
  assert_eq!(before[0].origin_name.as_deref(), Some("alpha.osm.pbf"));
  assert_eq!(before[0].url.as_deref(), Some(url.as_str()));

  let out = w.geolite_in(
    &dir,
    &[
      "osm-pbf-file",
      "--ls-endpoint",
      &s.url("/index.json"),
      "ls",
      "geofabrik",
    ],
  );
  assert_eq!(out.status, 0, "stderr: {}", out.stderr);
  let after = ledger(&database(&dir));
  let promoted = after
    .iter()
    .find(|r| r.id == before[0].id)
    .expect("the url row survives");
  assert_eq!(promoted.origin, 1);
  assert_eq!(promoted.origin_id.as_deref(), Some("alpha"));
  assert_eq!(promoted.origin_name.as_deref(), Some("Alpha"));
  assert_eq!(promoted.path, before[0].path);
  assert_eq!(after.iter().filter(|r| r.path == before[0].path).count(), 1);
}

// 08. extract then download
#[test]
#[ignore]
fn _08_a_file_extracted_before_being_downloaded_takes_the_download_origin() {
  let w = world();
  let dir = w.scratch("extract_then_download");
  let bytes = fixture_bytes(w);
  std::fs::write(dir.join("alpha.osm.pbf"), &bytes).expect("failed to copy the fixture");

  let out = w.geolite_in(
    &dir,
    &["exec", "extract-osm-pbf-blob-chunks", "alpha.osm.pbf"],
  );
  assert_eq!(out.status, 0, "stderr: {}", out.stderr);
  let before = ledger(&database(&dir));
  assert_eq!(before.len(), 1);
  assert_eq!(before[0].origin, 0);
  assert_eq!(
    before[0].path.as_deref(),
    Some(joined(&dir, "alpha.osm.pbf").as_str())
  );

  let s = stub::start(INDEX, vec![("alpha.osm.pbf", bytes)]);
  let url = s.url("/alpha.osm.pbf");
  download(w, &dir, &s.url("/index.json"), &url);
  let after = ledger(&database(&dir));
  assert_eq!(after.len(), 1);
  assert_eq!(after[0].id, before[0].id);
  assert_eq!(after[0].origin, 2);
  assert_eq!(after[0].url.as_deref(), Some(url.as_str()));
  assert_eq!(after[0].path, before[0].path);

  let chunks = open_sqlite_at(&dir.join("osm_data.sqlite3"));
  assert!(
    count(
      &chunks,
      &format!(
        "SELECT COUNT(*) FROM osm_pbf_blob_chunks WHERE file_id = {}",
        after[0].id
      )
    ) > 0,
    "the blob chunks stay linked to the same ledger row"
  );
  assert!(index_exists(
    &chunks,
    "osm_pbf_blob_chunks_search_by_file_and_type"
  ));
}

// 09. resolution by origin id
#[test]
#[ignore]
fn _09_extract_resolves_a_downloaded_file_by_its_geofabrik_id() {
  let w = world();
  let dir = w.scratch("resolve_by_id");
  let s = stub::start(INDEX, vec![("alpha.osm.pbf", fixture_bytes(w))]);
  download(w, &dir, &s.url("/index.json"), "alpha");

  for stage in ["extract-osm-pbf-blob-chunks", "extract-osm-pbf-header"] {
    let out = w.geolite_in(&dir, &["exec", stage, "alpha"]);
    assert_eq!(out.status, 0, "exec {stage} alpha failed:\n{}", out.stderr);
  }
  let conn = database(&dir);
  let rows = ledger(&conn);
  let alpha: Vec<&row> = rows
    .iter()
    .filter(|r| r.origin_id.as_deref() == Some("alpha"))
    .collect();
  assert_eq!(alpha.len(), 1);
  assert_eq!(alpha[0].origin, 1);
  let program: Option<String> = conn
    .query_row(
      "SELECT osm_header_writingprogram FROM osm_pbf_files WHERE origin_id = 'alpha'",
      [],
      |r| r.get(0),
    )
    .expect("failed to read the header column");
  assert!(
    program.is_some(),
    "the header stage must write on the resolved row"
  );
}

// 10. build from a url
#[test]
#[ignore]
fn _10_build_from_a_url_downloads_and_runs_every_stage() {
  let w = world();
  let dir = w.scratch("build_from_url");
  let s = stub::start(INDEX, vec![("alpha.osm.pbf", fixture_bytes(w))]);
  let url = s.url("/alpha.osm.pbf");

  let out = w.geolite_in(&dir, &["--threads", "1", "build", &url]);
  assert_eq!(
    out.status, 0,
    "build {url} failed:\n{}\n{}",
    out.stdout, out.stderr
  );
  for banner in ["── download", "saved", "── extract-osm-pbf-blob-chunks"] {
    assert!(
      out.stdout.contains(banner),
      "stdout lacks {banner}:\n{}",
      out.stdout
    );
  }

  assert!(
    dir.join("br.geolite").is_file(),
    "the build packs the base into one file"
  );
  assert!(
    !dir.join("br").exists(),
    "the folder of the base goes with the pack"
  );
  assert!(
    !dir.join("osm_data.sqlite3").exists(),
    "the ledger goes with the osm_data at the end of the build"
  );
}

// 11. idempotent stage
#[test]
#[ignore]
fn _11_re_running_a_stage_without_recreate_keeps_one_ledger_row_and_one_chunk_set() {
  let w = world();
  let dir = w.scratch("rerun_blob_chunks");
  std::fs::copy(&w.pbf, dir.join("brazil.osm.pbf")).expect("failed to copy the fixture");

  let mut seen = Vec::new();
  for _ in 0..2 {
    let out = w.geolite_in(
      &dir,
      &["exec", "extract-osm-pbf-blob-chunks", "brazil.osm.pbf"],
    );
    assert_eq!(out.status, 0, "stderr: {}", out.stderr);
    let rows = ledger(&database(&dir));
    assert_eq!(rows.len(), 1);
    let chunks = open_sqlite_at(&dir.join("osm_data.sqlite3"));
    seen.push((
      rows[0].id,
      count(
        &chunks,
        &format!(
          "SELECT COUNT(*) FROM osm_pbf_blob_chunks WHERE file_id = {}",
          rows[0].id
        ),
      ),
    ));
  }
  assert_eq!(
    seen[0], seen[1],
    "a re-run must keep the same row and chunk set"
  );
  assert!(seen[0].1 > 0);
}

// 12. cli contract
#[test]
#[ignore]
fn _12_osm_pbf_file_help_documents_the_endpoint_override_without_a_default() {
  let w = world();
  let out = w.geolite(&["osm-pbf-file", "--help"]);
  assert_eq!(out.status, 0, "stderr: {}", out.stderr);
  assert!(
    out.stdout.contains("--ls-endpoint"),
    "stdout: {}",
    out.stdout
  );
  assert!(
    out.stdout.contains("overrides the geofabrik index url"),
    "stdout: {}",
    out.stdout
  );
  assert!(
    !out.stdout.contains("download.geofabrik.de"),
    "the default endpoint belongs to the domain, not to the cli:\n{}",
    out.stdout
  );
}

// 13. coverage
#[test]
#[ignore]
fn _13_ls_caches_the_coverage_of_a_region_and_download_keeps_it() {
  let w = world();
  let dir = w.scratch("coverage_ls_download");
  let s = stub::start(
    INDEX_WITH_COVERAGE,
    vec![("alpha.osm.pbf", fixture_bytes(w))],
  );
  ls(w, &dir, &s.url("/index.json"));
  let alpha = coverage(&database(&dir), "alpha").expect("alpha has a geometry in the index");
  assert!(alpha.starts_with("MULTIPOLYGON"), "got {alpha}");
  assert!(
    alpha.contains("1 42") && alpha.contains("2 43"),
    "the polygon must keep its coordinates: {alpha}"
  );
  assert_eq!(
    coverage(&database(&dir), "beta"),
    None,
    "beta has no geometry in the index"
  );

  download(w, &dir, &s.url("/index.json"), "alpha");
  let conn = database(&dir);
  assert_eq!(
    coverage(&conn, "alpha").as_deref(),
    Some(alpha.as_str()),
    "the download must keep the coverage"
  );
  let downloaded = ledger(&conn)
    .into_iter()
    .find(|r| r.origin_id.as_deref() == Some("alpha"))
    .expect("alpha row");
  assert!(
    downloaded.path.is_some(),
    "the same row now carries the path"
  );
}

// 14. coverage on promotion
#[test]
#[ignore]
fn _14_a_url_download_receives_the_coverage_when_the_next_ls_promotes_it() {
  let w = world();
  let dir = w.scratch("coverage_promotion");
  let s = stub::start(
    INDEX_WITH_COVERAGE,
    vec![("alpha.osm.pbf", fixture_bytes(w))],
  );
  download(w, &dir, &s.url("/index.json"), &s.url("/alpha.osm.pbf"));
  {
    let conn = database(&dir);
    let rows = ledger(&conn);
    assert_eq!((rows.len(), rows[0].origin), (1, 2));
    assert_eq!(
      count(
        &conn,
        "SELECT COUNT(*) FROM osm_pbf_files WHERE origin_wkt IS NOT NULL"
      ),
      0,
      "a url download knows no coverage"
    );
  }
  ls(w, &dir, &s.url("/index.json"));
  let conn = database(&dir);
  // ls also caches beta, so the promoted alpha row is not the only one; the download row is.
  let rows = ledger(&conn);
  let downloaded: Vec<&row> = rows.iter().filter(|r| r.path.is_some()).collect();
  assert_eq!(downloaded.len(), 1, "only the downloaded file has a path");
  assert_eq!(
    downloaded[0].origin, 1,
    "the url row was promoted to geofabrik"
  );
  assert_eq!(downloaded[0].origin_id.as_deref(), Some("alpha"));
  assert!(
    coverage(&conn, "alpha").is_some_and(|wkt| wkt.starts_with("MULTIPOLYGON")),
    "the promotion must bring the coverage along"
  );
}

// 16. download twice
#[test]
#[ignore]
fn _16_downloading_the_same_url_twice_reuses_the_file_and_keeps_one_row() {
  let w = world();
  let dir = w.scratch("download_twice");
  let bytes = fixture_bytes(w);
  let s = stub::start(INDEX, vec![("alpha.osm.pbf", bytes.clone())]);
  let url = s.url("/alpha.osm.pbf");
  download(w, &dir, &s.url("/index.json"), &url);

  let again = plain(&download(w, &dir, &s.url("/index.json"), &url).stdout);
  for line in ["file already exists", "reused alpha.osm.pbf"] {
    assert!(again.contains(line), "missing {line:?} in:\n{again}");
  }
  assert!(
    !again.contains("saved"),
    "the second run must not download again:\n{again}"
  );
  let conn = database(&dir);
  let rows = ledger(&conn);
  assert_eq!(rows.len(), 1, "one file, one row");
  assert_eq!(
    rows[0].path.as_deref(),
    Some(joined(&dir, "alpha.osm.pbf").as_str())
  );
  let (size, md5) = download_columns(&conn, "path IS NOT NULL");
  assert_eq!(size as usize, bytes.len());
  assert_eq!(md5, format!("{:x}", md5::compute(&bytes)));
}

// 17. a path-like input never reaches the catalogue
#[test]
#[ignore]
fn _17_a_path_like_input_is_refused_without_asking_the_catalogue() {
  let w = world();
  let dir = w.scratch("download_path_like");
  let out = w.geolite_in(
    &dir,
    &[
      "osm-pbf-file",
      "--ls-endpoint",
      "http://127.0.0.1:1/index.json",
      "download",
      "./missing.osm.pbf",
    ],
  );
  assert_eq!(out.status, 0, "stderr: {}", out.stderr);
  assert!(
    plain(&out.stderr).contains("is not a valid url nor a known geofabrik id"),
    "stderr: {}",
    out.stderr
  );
  assert!(
    !out.stdout.contains("resolving"),
    "a path never reaches the catalogue:\n{}",
    out.stdout
  );
}

// 18. resolve by ledger id
#[test]
#[ignore]
fn _18_extract_resolves_a_ledger_id_and_names_an_unknown_one() {
  let w = world();
  let s = extracted(w, "resolve_by_ledger_id", "2", &[]);
  let out = plain(&stage(w, &s.dir, &["exec", "extract-osm-pbf-header", "1"]).stdout);
  for line in [
    "resolving '1'... done",
    "extracting header from brazil.osm.pbf... done",
  ] {
    assert!(out.contains(line), "missing {line:?} in:\n{out}");
  }

  let unknown = w.geolite_in(&s.dir, &["exec", "extract-osm-pbf-header", "999"]);
  assert_eq!(unknown.status, 0, "stderr: {}", unknown.stderr);
  assert!(
    plain(&unknown.stderr).contains("could not resolve '999'"),
    "stderr: {}",
    unknown.stderr
  );
}

// 19. a build from a file inside data_path
#[test]
#[ignore]
fn _19_a_build_from_a_file_inside_data_path_deletes_it_and_the_ledger_forgets_it() {
  let w = world();
  let dir = w.scratch("build_inside_data_path");
  std::fs::copy(&w.pbf, dir.join("brazil.osm.pbf")).expect("failed to copy the fixture");
  let out = w.geolite_in(&dir, &["--threads", "2", "build", "brazil.osm.pbf"]);
  assert_eq!(
    out.status, 0,
    "build failed:\n{}\n{}",
    out.stdout, out.stderr
  );
  let stdout = plain(&out.stdout);
  assert!(stdout.contains("skipping download"), "{stdout}");
  let pbf = stdout
    .find("deleted brazil.osm.pbf")
    .unwrap_or_else(|| panic!("the pbf inside data_path must be deleted:\n{stdout}"));
  let sibling = stdout
    .find("deleted osm_data.sqlite3")
    .unwrap_or_else(|| panic!("the osm_data sibling must be deleted:\n{stdout}"));
  assert!(pbf < sibling, "the pbf is reported before the sibling");
  assert!(stdout.contains("deleted 2 tables"), "{stdout}");
  assert!(!dir.join("brazil.osm.pbf").exists());
  assert!(!dir.join("osm_data.sqlite3").exists());
  let listing = plain(&w.geolite_in(&dir, &["osm-pbf-file", "ls", "local"]).stdout);
  assert!(listing.contains("no pbf files found"), "{listing}");
  assert!(
    !dir.join("osm_data.sqlite3").exists(),
    "listing the local files leaves no ledger behind"
  );

  let unresolved = w.geolite_in(&dir, &["exec", "extract-osm-pbf-header", "1"]);
  assert!(
    plain(&unresolved.stderr).contains("could not resolve '1'"),
    "the deleted file resolves to nothing:\n{}",
    unresolved.stderr
  );
  let result = query_at(w, &dir, "rua januario dos santos, santos 197");
  assert_eq!(
    first(&result)["house_number"]["kind"],
    "from_osm_data",
    "the built database is whole"
  );
}

// 20. the header stage stores the feature lists as json and leaves the fields the fixture lacks
// null
#[test]
#[ignore]
fn _20_the_header_stage_stores_the_features_as_json_and_leaves_the_absent_fields_null() {
  const SQL_HEADER_COLUMNS: &str = "
    SELECT JSON(osm_header_required_features),
      JSON(osm_header_optional_features),
      osm_header_bbox_wkt,
      osm_header_source,
      osm_header_osmosis_replication_timestamp,
      osm_header_osmosis_replication_sequence_number,
      osm_header_osmosis_replication_base_url
    FROM osm_pbf_files
  ";

  struct header_row {
    required: Option<String>,
    optional: Option<String>,
    bbox: Option<String>,
    source: Option<String>,
    timestamp: Option<i64>,
    sequence: Option<i64>,
    base_url: Option<String>,
  }

  let w = world();
  let header = extracted(w, "header_columns", "2", &[])
    .ledger()
    .query_row(SQL_HEADER_COLUMNS, [], |r| {
      Ok(header_row {
        required: r.get(0)?,
        optional: r.get(1)?,
        bbox: r.get(2)?,
        source: r.get(3)?,
        timestamp: r.get(4)?,
        sequence: r.get(5)?,
        base_url: r.get(6)?,
      })
    })
    .expect("failed to read the header columns");
  assert_eq!(
    header.required.as_deref(),
    Some(r#"["OsmSchema-V0.6","DenseNodes"]"#),
    "{REGENERATE}"
  );
  assert_eq!(
    header.optional.as_deref(),
    Some(r#"["Sort.Type_then_ID"]"#),
    "{REGENERATE}"
  );
  assert!(
    header.bbox.is_none()
      && header.source.is_none()
      && header.timestamp.is_none()
      && header.sequence.is_none()
      && header.base_url.is_none(),
    "the fixture header carries no bbox, source or osmosis fields; {REGENERATE}"
  );
}

// 21. a request that fails is tried again
#[test]
#[ignore]
fn _21_the_index_is_fetched_at_the_third_attempt_after_a_growing_wait() {
  let w = world();
  let dir = w.scratch("index_retry");
  let s = stub::start_failing(
    INDEX,
    vec![],
    vec![
      ("GET index.json", failure::closed),
      ("GET index.json", failure::status("503 Service Unavailable")),
    ],
  );
  let started = Instant::now();
  let out = ls(w, &dir, &s.url("/index.json"));
  assert!(out.stdout.contains("alpha"), "stdout: {}", out.stdout);
  assert_eq!(s.requests("GET index.json"), 3);
  assert!(
    started.elapsed() >= Duration::from_secs(6),
    "waited only {:?}",
    started.elapsed()
  );
}

// 22. a request that fails is tried again
#[test]
#[ignore]
fn _22_a_download_cut_in_half_resumes_and_ends_with_the_whole_file() {
  let w = world();
  let dir = w.scratch("download_retry");
  let bytes = fixture_bytes(w);
  let s = stub::start_failing(
    INDEX,
    vec![("alpha.osm.pbf", bytes.clone())],
    vec![
      (
        "HEAD alpha.osm.pbf",
        failure::status("503 Service Unavailable"),
      ),
      ("GET alpha.osm.pbf", failure::cut_in_half),
      ("GET alpha.osm.pbf.md5", failure::closed),
    ],
  );
  download(w, &dir, &s.url("/index.json"), "alpha");
  let saved = std::fs::read(dir.join("alpha.osm.pbf")).expect("the download must exist");
  assert!(
    saved == bytes,
    "{} bytes saved of {}",
    saved.len(),
    bytes.len()
  );
  for request in [
    "HEAD alpha.osm.pbf",
    "GET alpha.osm.pbf",
    "GET alpha.osm.pbf.md5",
  ] {
    assert_eq!(s.requests(request), 2, "{request}");
  }
}

// 23. a request that fails is tried again
#[test]
#[ignore]
fn _23_the_index_gives_up_after_three_attempts_and_at_once_when_it_is_not_found() {
  let w = world();
  for (name, status, attempts) in [
    ("index_gives_up", "503 Service Unavailable", 3),
    ("index_not_found", "404 Not Found", 1),
  ] {
    let dir = w.scratch(name);
    let s = stub::start_failing(
      INDEX,
      vec![],
      vec![("GET index.json", failure::status(status)); 4],
    );
    let endpoint = s.url("/index.json");
    let out = w.geolite_in(
      &dir,
      &[
        "osm-pbf-file",
        "--ls-endpoint",
        &endpoint,
        "ls",
        "geofabrik",
      ],
    );
    assert_ne!(out.status, 0, "{status} must fail");
    assert!(
      out.stderr.contains("failed to fetch geofabrik index"),
      "stderr: {}",
      out.stderr
    );
    assert_eq!(s.requests("GET index.json"), attempts, "{status}");
  }
}
