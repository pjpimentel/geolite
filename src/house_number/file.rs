use std::collections::HashMap;
use std::fs::File;
use std::io::{BufWriter, Seek, SeekFrom, Write};
use std::path::Path;

use prost::Message;

use super::block::{self, block_row};
use super::message::{
  admin_levels_moved_msg, admin_levels_removed_msg, header_msg, index_msg, record_kind, record_msg,
};
use crate::database::pack::packed_bytes;

const VERSION: u32 = 1;
const MAGIC: &[u8; 8] = b"GEOHNUM1";
const FOOTER_LEN: usize = 16;
const ADMIN_LEVELS_PER_BLOCK: usize = 32;

struct frames<'a> {
  bytes: &'a [u8],
  at: usize,
}

impl<'a> Iterator for frames<'a> {
  type Item = &'a [u8];

  fn next(&mut self) -> Option<&'a [u8]> {
    let mut rest = &self.bytes[self.at..];
    let length = prost::decode_length_delimiter(&mut rest).ok()?;
    let message = rest.get(..length)?;
    self.at = self.bytes.len() - rest.len() + length;
    Some(message)
  }
}

fn index_offset(bytes: &[u8]) -> Option<usize> {
  let footer = bytes.len().checked_sub(FOOTER_LEN)?;
  let (offset, magic) = bytes[footer..].split_at(8);
  if magic != MAGIC {
    return None;
  }
  let offset = u64::from_le_bytes(offset.try_into().ok()?) as usize;
  (offset <= footer).then_some(offset)
}

fn records_of(bytes: &[u8]) -> &[u8] {
  &bytes[..index_offset(bytes).unwrap_or(bytes.len())]
}

fn read_header(message: &[u8]) -> u8 {
  let header = header_msg::decode(message).expect("failed to decode the header of the house numbers");
  assert_eq!(
    header.version, VERSION,
    "house numbers written in another version of the format — rebuild required"
  );
  u8::try_from(header.coordinate_precision).expect("the precision of the house numbers is a digit")
}

fn decode_record(message: &[u8]) -> record_kind {
  record_msg::decode(message)
    .ok()
    .and_then(|record| record.kind)
    .expect("failed to decode a record of the house numbers")
}

fn decode_rows(message: &[u8]) -> Vec<block_row> {
  match decode_record(message) {
    record_kind::numbers(numbers) => block::decode(numbers),
    _ => None,
  }
  .expect("failed to decode a block of house numbers")
}

pub struct contents {
  pub precision: u8,
  pub rows: Vec<block_row>,
}

// walked from the last record to the first, so what moved or left after a number was written is
// one lookup per number instead of one pass over every number per record
pub fn read_all(bytes: &[u8]) -> Option<contents> {
  let mut frames = frames {
    bytes: records_of(bytes),
    at: 0,
  };
  let precision = read_header(frames.next()?);
  let records: Vec<&[u8]> = frames.collect();

  let mut now: HashMap<u64, Option<u64>> = HashMap::new();
  let mut written: Vec<Vec<block_row>> = Vec::new();
  for message in records.into_iter().rev() {
    match decode_record(message) {
      record_kind::numbers(numbers) => {
        let mut rows = block::decode(numbers).expect("failed to decode a block of house numbers");
        rows.retain_mut(|row| {
          let owner = now.get(&row.admin_level_id).copied();
          let kept = owner.unwrap_or(Some(row.admin_level_id));
          row.admin_level_id = kept.unwrap_or_default();
          kept.is_some()
        });
        written.push(rows);
      }
      record_kind::moved(moved) => {
        let resolved: Vec<(u64, Option<u64>)> = moved
          .from
          .into_iter()
          .zip(moved.to)
          .map(|(from, to)| (from, now.get(&to).copied().unwrap_or(Some(to))))
          .collect();
        now.extend(resolved);
      }
      record_kind::removed(removed) => {
        now.extend(removed.admin_level_id.into_iter().map(|id| (id, None)));
      }
    }
  }

  let mut rows: Vec<block_row> = Vec::with_capacity(written.iter().map(Vec::len).sum());
  while let Some(mut earliest) = written.pop() {
    rows.append(&mut earliest);
  }
  rows.sort_by_key(|row| row.node_id);
  rows.dedup_by_key(|row| row.node_id);
  rows.sort_unstable_by_key(|row| (row.admin_level_id, row.node_id));
  Some(contents { precision, rows })
}

pub fn holds_numbers(bytes: &[u8]) -> bool {
  frames {
    bytes: records_of(bytes),
    at: 0,
  }
  .skip(1)
  .any(|message| matches!(decode_record(message), record_kind::numbers(_)))
}

pub struct appender {
  file: File,
  precision: u8,
}

impl appender {
  pub fn open(path: &str, precision: u8) -> Self {
    let bytes = std::fs::read(path).unwrap_or_default();
    let mut written = frames {
      bytes: records_of(&bytes),
      at: 0,
    };
    let precision_written = written.next().map(read_header);
    written.by_ref().for_each(drop);

    let mut file = File::options()
      .create(true)
      .truncate(false)
      .write(true)
      .open(path)
      .expect("failed to open the house numbers to append");
    file
      .set_len(written.at as u64)
      .and_then(|()| file.seek(SeekFrom::End(0)))
      .expect("failed to reach the end of the house numbers");
    if precision_written.is_none() {
      write_header(&mut file, precision).expect("failed to write the header of the house numbers");
    }
    appender {
      file,
      precision: precision_written.unwrap_or(precision),
    }
  }

  pub fn precision(&self) -> u8 {
    self.precision
  }

  pub fn numbers(&mut self, rows: &[block_row]) {
    self.record(record_kind::numbers(block::encode(rows)));
  }

  pub fn moved(&mut self, moves: &[(i64, i64)]) {
    self.record(record_kind::moved(admin_levels_moved_msg {
      from: moves.iter().map(|&(from, _)| from as u64).collect(),
      to: moves.iter().map(|&(_, to)| to as u64).collect(),
    }));
  }

  pub fn removed(&mut self, ids: &[i64]) {
    self.record(record_kind::removed(admin_levels_removed_msg {
      admin_level_id: ids.iter().map(|&id| id as u64).collect(),
    }));
  }

  pub fn sync(&self) {
    self
      .file
      .sync_data()
      .expect("failed to sync the house numbers");
  }

  fn record(&mut self, kind: record_kind) {
    self
      .file
      .write_all(&framed(kind))
      .expect("failed to append to the house numbers");
  }
}

fn framed(kind: record_kind) -> Vec<u8> {
  record_msg { kind: Some(kind) }.encode_length_delimited_to_vec()
}

fn write_header(out: &mut impl Write, precision: u8) -> std::io::Result<usize> {
  let header = header_msg {
    version: VERSION,
    coordinate_precision: precision.into(),
  }
  .encode_length_delimited_to_vec();
  out.write_all(&header)?;
  Ok(header.len())
}

pub fn write_optimized(path: &str, contents: &contents) {
  let part = format!("{path}.part");
  let write = || -> std::io::Result<()> {
    let mut out = BufWriter::new(File::create(&part)?);
    let mut offset = write_header(&mut out, contents.precision)?;
    let mut index = index_msg::default();
    let mut last = 0u64;
    for rows in blocks_of(&contents.rows) {
      let record = framed(record_kind::numbers(block::encode(rows)));
      out.write_all(&record)?;
      let first = rows[0].admin_level_id;
      index.first_admin_level_id.push(first - last);
      index.length.push(record.len() as u32);
      last = first;
      offset += record.len();
    }
    out.write_all(&index.encode_length_delimited_to_vec())?;
    out.write_all(&(offset as u64).to_le_bytes())?;
    out.write_all(MAGIC)?;
    out.into_inner()?.sync_all()?;
    std::fs::rename(&part, path)
  };
  write().expect("failed to write the optimized house numbers");
}

fn blocks_of(mut rows: &[block_row]) -> impl Iterator<Item = &[block_row]> {
  std::iter::from_fn(move || {
    let length: usize = rows
      .chunk_by(|a, b| a.admin_level_id == b.admin_level_id)
      .take(ADMIN_LEVELS_PER_BLOCK)
      .map(<[block_row]>::len)
      .sum();
    let (block, rest) = rows.split_at(length);
    rows = rest;
    (!block.is_empty()).then_some(block)
  })
}

struct indexed_block {
  first_admin_level_id: u64,
  offset: usize,
  length: usize,
}

struct indexed {
  bytes: packed_bytes,
  blocks: Vec<indexed_block>,
}

enum storage {
  optimized(indexed),
  under_construction(Vec<block_row>),
}

pub struct reader {
  precision: u8,
  storage: storage,
}

impl reader {
  pub fn open(path: &Path) -> Option<reader> {
    Self::over(packed_bytes::of_file(path)?)
  }

  pub fn over(bytes: packed_bytes) -> Option<reader> {
    match index_offset(&bytes) {
      Some(offset) => Self::optimized(bytes, offset),
      None => read_all(&bytes).map(|contents| reader {
        precision: contents.precision,
        storage: storage::under_construction(contents.rows),
      }),
    }
  }

  fn optimized(bytes: packed_bytes, index_at: usize) -> Option<reader> {
    let index = index_msg::decode_length_delimited(&bytes[index_at..bytes.len() - FOOTER_LEN])
      .expect("failed to decode the index of the house numbers");
    let mut frames = frames {
      bytes: &bytes[..index_at],
      at: 0,
    };
    let precision = read_header(frames.next()?);
    let mut offset = frames.at;
    let mut first_admin_level_id = 0;
    let blocks = index
      .first_admin_level_id
      .into_iter()
      .zip(index.length)
      .map(|(difference, length)| {
        first_admin_level_id += difference;
        let block = indexed_block {
          first_admin_level_id,
          offset,
          length: length as usize,
        };
        offset += block.length;
        block
      })
      .collect();
    Some(reader {
      precision,
      storage: storage::optimized(indexed { bytes, blocks }),
    })
  }

  pub fn precision(&self) -> u8 {
    self.precision
  }

  pub fn rows_of(&self, admin_level_ids: &[i64]) -> Vec<block_row> {
    let mut wanted: Vec<u64> = admin_level_ids.iter().map(|&id| id as u64).collect();
    wanted.sort_unstable();
    wanted.dedup();
    match &self.storage {
      storage::under_construction(rows) => wanted
        .into_iter()
        .flat_map(|id| {
          let start = rows.partition_point(|row| row.admin_level_id < id);
          rows[start..]
            .iter()
            .take_while(move |row| row.admin_level_id == id)
            .cloned()
        })
        .collect(),
      storage::optimized(indexed) => {
        let block_of = |id: &u64| {
          indexed
            .blocks
            .partition_point(|block| block.first_admin_level_id <= *id)
        };
        wanted
          .chunk_by(|a, b| block_of(a) == block_of(b))
          .filter_map(|ids| Some((ids, &indexed.blocks[block_of(&ids[0]).checked_sub(1)?])))
          .flat_map(|(ids, block)| {
            let mut frames = frames {
              bytes: &indexed.bytes[block.offset..block.offset + block.length],
              at: 0,
            };
            let mut rows =
              decode_rows(frames.next().expect("the index points at a block of house numbers"));
            rows.retain(|row| ids.binary_search(&row.admin_level_id).is_ok());
            rows
          })
          .collect()
      }
    }
  }
}
