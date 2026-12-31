use std::collections::BTreeSet;
use std::path::Path;

use prost::Message;

use super::harness::{is_packed, packed_entry};
use super::location_message::{cells_block_msg, location_header_msg, location_index_msg};

pub const FILE: &str = "admin_levels_by_location.pbf";
const FOOTER_LEN: usize = 16;
const MAGIC: &[u8] = b"GEOALOC1";

// the file as the contract of `admin_levels_by_location.proto` describes it, read by its own rules
// and not by the reader under test
pub struct written {
  pub blocks: Vec<cells_block_msg>,
  pub lengths: Vec<u32>,
  pub index: location_index_msg,
}

pub fn parse(bytes: &[u8]) -> written {
  assert!(bytes.ends_with(MAGIC), "the file ends with its magic");
  let footer = bytes.len() - FOOTER_LEN;
  let index_at = u64::from_le_bytes(bytes[footer..footer + 8].try_into().unwrap()) as usize;
  let index = location_index_msg::decode_length_delimited(&bytes[index_at..]).expect("an index");
  let mut rest = &bytes[..index_at];
  let header = location_header_msg::decode_length_delimited(&mut rest).expect("a header");
  assert_eq!(header.version, 1);
  let (mut blocks, mut lengths) = (Vec::new(), Vec::new());
  while !rest.is_empty() {
    let before = rest.len();
    blocks.push(cells_block_msg::decode_length_delimited(&mut rest).expect("a block"));
    lengths.push((before - rest.len()) as u32);
  }
  written {
    blocks,
    lengths,
    index,
  }
}

pub fn summed(differences: &[u64]) -> Vec<u64> {
  differences
    .iter()
    .scan(0, |last, difference| {
      *last += difference;
      Some(*last)
    })
    .collect()
}

impl written {
  // the row and the column of every cell from the south west corner of the map, with its ids
  pub fn cells(&self) -> Vec<((u64, u64), Vec<u64>)> {
    let numbers: Vec<u64> = self.index.block.iter().map(|&n| n.into()).collect();
    summed(&numbers)
      .into_iter()
      .zip(&self.blocks)
      .flat_map(|(number, block)| {
        let positions: Vec<u64> = block.cell.iter().map(|&n| n.into()).collect();
        let mut rest = block.admin_level_id.as_slice();
        summed(&positions)
          .into_iter()
          .zip(&block.admin_level_count)
          .map(move |(position, &count)| {
            let (own, others) = rest.split_at(count as usize);
            rest = others;
            let row = number / 720 * 10 + position / 10;
            let column = number % 720 * 10 + position % 10;
            ((row, column), summed(own))
          })
          .collect::<Vec<_>>()
      })
      .collect()
  }

  pub fn large_ids(&self) -> Vec<u64> {
    let large = self.index.large.as_ref();
    summed(large.map_or(&[], |large| large.admin_level_id.as_slice()))
  }
}

pub fn bytes_beside(sqlite: &Path) -> Option<Vec<u8>> {
  if is_packed(sqlite) {
    return packed_entry(sqlite, FILE);
  }
  std::fs::read(sqlite.with_file_name(FILE)).ok()
}

// how many admin levels the file of a base finds by location, 0 when the base has no file
pub fn located_count(sqlite: &Path) -> i64 {
  let Some(written) = bytes_beside(sqlite).map(|bytes| parse(&bytes)) else {
    return 0;
  };
  let mut ids: BTreeSet<u64> = written.large_ids().into_iter().collect();
  ids.extend(written.cells().into_iter().flat_map(|(_, ids)| ids));
  ids.len() as i64
}
