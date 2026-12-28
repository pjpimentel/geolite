use geo::Point;
use rusqlite::Connection;
use std::collections::{HashMap, HashSet};
use std::path::Path;

use super::block::{block_row, written_number};
use super::entity::house_number_link;
use super::file::{self, appender, reader};
use super::policy;
use super::value::house_number;
use crate::admin_level::twkb;
use crate::database::store;

const NUMBERS_PER_RECORD: usize = 8_192;

pub struct candidate_row {
  pub id: u64,
  pub number: house_number,
  pub addr_street: Option<String>,
  pub lon: f64,
  pub lat: f64,
}

pub fn load_all_candidates(conn: &Connection) -> Vec<candidate_row> {
  const SQL_LOAD_ALL_CANDIDATES: &str = "
    SELECT
      id,
      CAST({number_select} AS TEXT) AS number,
      {street_select} AS addr_street,
      CAST(payload->>'lon' AS REAL) AS lon,
      CAST(payload->>'lat' AS REAL) AS lat
    FROM osm_nodes
    WHERE {number_select} IS NOT NULL
  ";

  let number_select = crate::osm_tag::select::coalesce_of("payload", policy::NUMBER_TAGS);
  let street_select = crate::osm_tag::select::coalesce_of("payload", policy::STREET_TAGS);
  let sql = SQL_LOAD_ALL_CANDIDATES
    .replace("{number_select}", &number_select)
    .replace("{street_select}", &street_select);
  let mut stmt = conn
    .prepare(&sql)
    .expect("failed to prepare load all candidates");
  stmt
    .query_map([], |row| {
      Ok((
        row.get::<_, u64>(0)?,
        row.get::<_, String>(1)?,
        row.get::<_, Option<String>>(2)?,
        row.get::<_, f64>(3)?,
        row.get::<_, f64>(4)?,
      ))
    })
    .expect("failed to query candidates")
    .map(|r| r.expect("failed to read candidate row"))
    .filter_map(|(id, raw, addr_street, lon, lat)| {
      house_number::normalize(&raw).map(|number| candidate_row {
        id,
        number,
        addr_street,
        lon,
        lat,
      })
    })
    .collect()
}

pub struct stored_number {
  pub node_id: u64,
  pub number: house_number,
  pub point: Point<f64>,
}

pub struct house_numbers(Option<reader>);

impl house_numbers {
  pub fn of_base(sqlite_path: &str) -> Self {
    let opened = if store::is_packed_path(sqlite_path) {
      crate::database::pack::packed_base::open(Path::new(sqlite_path)).and_then(|packed| {
        let range = packed.entry(store::HOUSE_NUMBERS_FILE)?;
        reader::over(packed.bytes(range))
      })
    } else {
      reader::open(Path::new(&store::house_numbers_path_of(sqlite_path)))
    };
    house_numbers(opened)
  }

  pub fn numbers_by_admin_level(
    &self,
    admin_level_ids: &[i64],
  ) -> HashMap<i64, Vec<stored_number>> {
    let mut by_admin_level: HashMap<i64, Vec<stored_number>> = HashMap::new();
    let Some(reader) = &self.0 else {
      return by_admin_level;
    };
    let scale = twkb::scale_of(reader.precision());
    for row in reader.rows_of(admin_level_ids) {
      by_admin_level
        .entry(row.admin_level_id as i64)
        .or_default()
        .push(stored_number {
          node_id: row.node_id,
          number: house_number::from_stored(&row.number.into_text()),
          point: Point::new(f64::from(row.lon) / scale, f64::from(row.lat) / scale),
        });
    }
    by_admin_level
  }
}

fn sqlite_path_of(base: &Connection) -> &str {
  base.path().expect("a base is a file")
}

fn rows_of(sqlite_path: &str) -> Vec<block_row> {
  std::fs::read(store::house_numbers_path_of(sqlite_path))
    .ok()
    .and_then(|bytes| file::read_all(&bytes))
    .map(|contents| contents.rows)
    .unwrap_or_default()
}

fn appender_of(base: &Connection, precision: u8) -> appender {
  appender::open(&store::house_numbers_path_of(sqlite_path_of(base)), precision)
}

pub fn append_links(
  base: &Connection,
  mut links: Vec<house_number_link>,
  precision: u8,
  mut on_append: impl FnMut(u64),
) {
  let known: HashSet<u64> = rows_of(sqlite_path_of(base))
    .into_iter()
    .map(|row| row.node_id)
   .collect();
  links.retain(|link| !known.contains(&link.node_id));
  if links.is_empty() {
    return;
  }
  let mut appender = appender_of(base, precision);
  let scale = twkb::scale_of(appender.precision());
  let fixed = |degrees: f64| (degrees * scale).round() as i32;
  for chunk in links.chunks(NUMBERS_PER_RECORD) {
    let mut rows: Vec<block_row> = chunk
      .iter()
      .map(|link| block_row {
        admin_level_id: link.street_id.raw(),
        node_id: link.node_id,
        number: written_number::of(link.number.stored_form()),
        lon: fixed(link.point.x()),
        lat: fixed(link.point.y()),
      })
      .collect();
    rows.sort_unstable_by_key(|row| (row.admin_level_id, row.node_id));
    appender.numbers(&rows);
    on_append(rows.len() as u64);
  }
  appender.sync();
}

pub fn count_by_admin_level(sqlite_path: &str) -> HashMap<i64, u64> {
  let mut counts: HashMap<i64, u64> = HashMap::new();
  for row in rows_of(sqlite_path) {
    *counts.entry(row.admin_level_id as i64).or_default() += 1;
  }
  counts
}

pub fn count_of_base(base: &Connection) -> HashMap<i64, u64> {
  count_by_admin_level(sqlite_path_of(base))
}

pub fn repoint_admin_levels(
  base: &Connection,
  counts: &HashMap<i64, u64>,
  moves: &[(i64, i64)],
) -> u64 {
  let numbered: Vec<(i64, i64)> = moves
    .iter()
    .copied()
    .filter(|(from, _)| counts.contains_key(from))
    .collect();
  append_to(base, !numbered.is_empty(), |appender| appender.moved(&numbered));
  numbered.iter().map(|(from, _)| counts[from]).sum()
}

pub fn remove_admin_levels(base: &Connection, ids: &[i64]) -> u64 {
  let counts = count_of_base(base);
  let numbered: Vec<i64> = ids
    .iter()
    .copied()
    .filter(|id| counts.contains_key(id))
    .collect();
  append_to(base, !numbered.is_empty(), |appender| appender.removed(&numbered));
  numbered.iter().map(|id| counts[id]).sum()
}

fn append_to(base: &Connection, wanted: bool, append: impl FnOnce(&mut appender)) {
  if !wanted {
    return;
  }
  let precision =
    crate::presets::for_country(store::country_of_base(base)).geometry_precision;
  let mut appender = appender_of(base, precision);
  append(&mut appender);
  appender.sync();
}

pub fn any(base: &Connection) -> bool {
  let path = sqlite_path_of(base);
  if !store::is_packed_path(path) {
    return std::fs::read(store::house_numbers_path_of(path)).is_ok_and(|bytes| file::holds_numbers(&bytes));
  }
  crate::database::pack::packed_base::open(Path::new(path)).is_some_and(|packed| {
    packed
      .entry(store::HOUSE_NUMBERS_FILE)
      .is_some_and(|range| file::holds_numbers(&packed.bytes(range)))
  })
}

pub fn optimize(sqlite_path: &str) -> Option<(u64, u64)> {
  let path = store::house_numbers_path_of(sqlite_path);
  let bytes = std::fs::read(&path).ok()?;
  let contents = file::read_all(&bytes)?;
  file::write_optimized(&path, &contents);
  let after = std::fs::metadata(&path).map(|metadata| metadata.len()).ok()?;
  Some((bytes.len() as u64, after))
}
