use std::ops::Range;

use prost::Message;

use super::geometry::bounding_box;
use super::location_grid::{cell, coverage, window};
use super::location_message::{
  cells_block_msg, large_admin_levels_msg, location_header_msg, location_index_msg,
};
use crate::database::framed_file::{self, frames, indexed_writer};
use crate::database::pack::packed_bytes;

const VERSION: u32 = 1;
const MAGIC: &[u8; 8] = b"GEOALOC1";
const BOX_SCALE: f64 = 1e7;

pub struct large_admin_level {
  pub id: u64,
  pub bbox: bounding_box,
}

#[derive(Default)]
pub struct contents {
  pub located: Vec<(cell, u64)>,
  pub large: Vec<large_admin_level>,
}

pub fn write(path: &str, mut contents: contents) {
  contents.located.sort_unstable();
  contents.large.sort_unstable_by_key(|large| large.id);
  let write = || -> std::io::Result<()> {
    let mut out = indexed_writer::create(path)?;
    out.message(&location_header_msg { version: VERSION })?;
    let mut index = location_index_msg::default();
    let mut last = 0;
    for located in contents.located.chunk_by(|(a, _), (b, _)| a.block() == b.block()) {
      let block = located[0].0.block();
      index.length.push(out.message(&encode_block(located))?);
      index.block.push(block - last);
      last = block;
    }
    index.large = Some(encode_large(&contents.large));
    out.finish(&index, MAGIC)
  };
  write().expect("failed to write the admin levels by location");
}

fn encode_block(located: &[(cell, u64)]) -> cells_block_msg {
  let mut block = cells_block_msg::default();
  let mut last_position = 0;
  for in_cell in located.chunk_by(|(a, _), (b, _)| a == b) {
    let position = in_cell[0].0.position();
    block.cell.push(position - last_position);
    block.admin_level_count.push(in_cell.len() as u32);
    last_position = position;
    let mut last_id = 0;
    for &(_, id) in in_cell {
      block.admin_level_id.push(id - last_id);
      last_id = id;
    }
  }
  block
}

fn encode_large(large: &[large_admin_level]) -> large_admin_levels_msg {
  let fixed = |degrees: f64| (degrees * BOX_SCALE).round() as i32;
  let mut encoded = large_admin_levels_msg::default();
  let mut last = 0;
  for area in large {
    encoded.admin_level_id.push(area.id - last);
    encoded.min_lon.push(fixed(area.bbox.min_lon));
    encoded.max_lon.push(fixed(area.bbox.max_lon));
    encoded.min_lat.push(fixed(area.bbox.min_lat));
    encoded.max_lat.push(fixed(area.bbox.max_lat));
    last = area.id;
  }
  encoded
}

fn decode_large(large: large_admin_levels_msg) -> Vec<large_admin_level> {
  let degrees = |fixed: i32| f64::from(fixed) / BOX_SCALE;
  let mut id = 0;
  large
    .admin_level_id
    .into_iter()
    .zip(large.min_lon.into_iter().zip(large.max_lon))
    .zip(large.min_lat.into_iter().zip(large.max_lat))
    .map(|((difference, (min_lon, max_lon)), (min_lat, max_lat))| {
      id += difference;
      large_admin_level {
        id,
        bbox: bounding_box {
          min_lon: degrees(min_lon),
          max_lon: degrees(max_lon),
          min_lat: degrees(min_lat),
          max_lat: degrees(max_lat),
        },
      }
    })
    .collect()
}

struct indexed_block {
  block: u32,
  bytes: Range<usize>,
}

pub struct reader {
  bytes: packed_bytes,
  blocks: Vec<indexed_block>,
  large: Vec<large_admin_level>,
}

impl reader {
  pub fn over(bytes: packed_bytes) -> Option<reader> {
    let index_at = framed_file::index_offset(&bytes, MAGIC)?;
    let index: location_index_msg = framed_file::decode_index(&bytes, index_at)
      .expect("failed to decode the index of the admin levels by location");
    let mut frames = frames::over(&bytes[..index_at]);
    let header = location_header_msg::decode(frames.next()?)
      .expect("failed to decode the header of the admin levels by location");
    assert_eq!(
      header.version, VERSION,
      "admin levels by location written in another version of the format — rebuild required"
    );
    let (mut offset, mut block) = (frames.at(), 0);
    let blocks = index
      .block
      .into_iter()
      .zip(index.length)
      .map(|(difference, length)| {
        block += difference;
        let start = offset;
        offset += length as usize;
        indexed_block {
          block,
          bytes: start..offset,
        }
      })
      .collect();
    Some(reader {
      blocks,
      large: decode_large(index.large.unwrap_or_default()),
      bytes,
    })
  }

  pub fn large(&self) -> &[large_admin_level] {
    &self.large
  }

  pub fn each_cell(&self, window: &window, mut visit: impl FnMut(coverage, &[u64])) {
    let mut ids: Vec<u64> = Vec::new();
    for wanted in window.blocks() {
      let start = self.blocks.partition_point(|indexed| indexed.block < *wanted.start());
      for indexed in self.blocks[start..]
        .iter()
        .take_while(|indexed| indexed.block <= *wanted.end())
      {
        let message = frames::over(&self.bytes[indexed.bytes.clone()])
          .next()
          .and_then(|message| cells_block_msg::decode(message).ok())
          .expect("failed to decode a block of the admin levels by location");
        let (mut position, mut from) = (0, 0);
        for (difference, count) in message.cell.iter().zip(&message.admin_level_count) {
          position += difference;
          let to = from + *count as usize;
          let covered = window.coverage_of(indexed.block, position);
          if covered != coverage::outside {
            let mut id = 0;
            ids.clear();
            ids.extend(message.admin_level_id[from..to].iter().map(|difference| {
              id += difference;
              id
            }));
            visit(covered, &ids);
          }
          from = to;
        }
      }
    }
  }
}
