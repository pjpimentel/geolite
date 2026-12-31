use std::fs::OpenOptions;
use std::io::Write;
use std::path::Path;

use geo::{Geometry, Point};
use prost::Message;

use super::block::{self, block_row, written_number};
use super::harness::{is_packed, packed_entry};
use super::message::{header_msg, index_msg, record_kind, record_msg};

pub const FILE: &str = "house_numbers.pbf";
pub const PRECISION: u8 = 5;
const FOOTER_LEN: usize = 16;
const MAGIC: &[u8] = b"GEOHNUM1";

// the file as the contract of `house_numbers.proto` describes it, read by its own rules and not
// by the reader under test
pub struct written {
  pub precision: u8,
  pub records: Vec<record_kind>,
  pub index: Option<index_msg>,
}

pub fn parse(bytes: &[u8]) -> written {
  let index_at = bytes.ends_with(MAGIC).then(|| {
    let footer = bytes.len() - FOOTER_LEN;
    u64::from_le_bytes(bytes[footer..footer + 8].try_into().unwrap()) as usize
  });
  let mut rest = &bytes[..index_at.unwrap_or(bytes.len())];
  let header = header_msg::decode_length_delimited(&mut rest).expect("a header");
  let mut records = Vec::new();
  while !rest.is_empty() {
    let record = record_msg::decode_length_delimited(&mut rest).expect("a record");
    records.push(record.kind.expect("a kind of record"));
  }
  written {
    precision: header.coordinate_precision as u8,
    records,
    index: index_at.map(|at| index_msg::decode_length_delimited(&bytes[at..]).expect("an index")),
  }
}

fn standing_rows(records: Vec<record_kind>) -> Vec<block_row> {
  let mut rows: Vec<block_row> = Vec::new();
  for record in records {
    match record {
      record_kind::numbers(numbers) => rows.extend(block::decode(numbers).expect("a block")),
      record_kind::moved(moved) => {
        for row in &mut rows {
          if let Some(at) = moved.from.iter().position(|id| *id == row.admin_level_id) {
            row.admin_level_id = moved.to[at];
          }
        }
      }
      record_kind::removed(removed) => {
        rows.retain(|row| !removed.admin_level_id.contains(&row.admin_level_id));
      }
    }
  }
  rows
}

pub fn bytes_beside(sqlite: &Path) -> Option<Vec<u8>> {
  if is_packed(sqlite) {
    return packed_entry(sqlite, FILE);
  }
  std::fs::read(sqlite.with_file_name(FILE)).ok()
}

// the house numbers of a base as the rows of a temporary table, `id` being their order in the file
pub fn load_into(conn: &rusqlite::Connection, sqlite: &Path) {
  const SQL_CREATE: &str = "
    CREATE TEMP TABLE house_numbers (
      id INTEGER PRIMARY KEY,
      node_id INTEGER NOT NULL,
      admin_level_id INTEGER NOT NULL,
      number TEXT NOT NULL,
      wkb BLOB NOT NULL
    )
  ";
  const SQL_INSERT: &str = "
    INSERT INTO house_numbers (
      node_id,
      admin_level_id,
      number,
      wkb
    ) VALUES (
      ?1,
      ?2,
      ?3,
      ?4
    )
  ";

  conn
    .execute_batch(SQL_CREATE)
    .expect("failed to create the table of the house numbers");
  let Some(written) = bytes_beside(sqlite).map(|bytes| parse(&bytes)) else {
    return;
  };
  let scale = 10f64.powi(written.precision.into());
  let tx = conn
    .unchecked_transaction()
    .expect("failed to begin transaction");
  for row in standing_rows(written.records) {
    let point = Point::new(f64::from(row.lon) / scale, f64::from(row.lat) / scale);
    let wkb = super::twkb::encode(&Geometry::Point(point), written.precision);
    tx.execute(
      SQL_INSERT,
      rusqlite::params![row.node_id, row.admin_level_id, row.number.into_text(), wkb],
    )
    .expect("failed to load a house number");
  }
  tx.commit().expect("failed to commit");
}

pub struct synthetic<'a> {
  pub node_id: u64,
  pub admin_level_id: i64,
  pub number: &'a str,
  pub point: Point<f64>,
}

// one more record at the end of a file under construction, the way a stage writes one
pub fn append(sqlite: &Path, numbers: &[synthetic]) {
  let path = sqlite.with_file_name(FILE);
  let written = std::fs::read(&path).unwrap_or_default();
  assert!(
    !written.ends_with(MAGIC),
    "an optimized file takes no record"
  );
  let scale = 10f64.powi(PRECISION.into());
  let mut rows: Vec<block_row> = numbers
    .iter()
    .map(|number| block_row {
      admin_level_id: number.admin_level_id as u64,
      node_id: number.node_id,
      number: written_number::of(number.number),
      lon: (number.point.x() * scale).round() as i32,
      lat: (number.point.y() * scale).round() as i32,
    })
    .collect();
  rows.sort_by_key(|row| (row.admin_level_id, row.node_id));
  let record = record_msg {
    kind: Some(record_kind::numbers(block::encode(&rows))),
  };
  let header = header_msg {
    version: 1,
    coordinate_precision: PRECISION.into(),
  };
  let mut file = OpenOptions::new()
    .create(true)
    .append(true)
    .open(&path)
    .expect("failed to open the house numbers to append");
  if written.is_empty() {
    file
      .write_all(&header.encode_length_delimited_to_vec())
      .expect("failed to write the header");
  }
  file
    .write_all(&record.encode_length_delimited_to_vec())
    .expect("failed to write the record");
}
