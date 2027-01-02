use std::fs::File;
use std::io::{BufWriter, Write};

use prost::Message;

const FOOTER_LEN: usize = 16;

pub type magic = [u8; 8];

pub struct frames<'a> {
  bytes: &'a [u8],
  at: usize,
}

impl<'a> frames<'a> {
  pub fn over(bytes: &'a [u8]) -> Self {
    frames { bytes, at: 0 }
  }

  pub fn at(&self) -> usize {
    self.at
  }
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

pub fn index_offset(bytes: &[u8], magic: &magic) -> Option<usize> {
  let footer = bytes.len().checked_sub(FOOTER_LEN)?;
  let (offset, ending) = bytes[footer..].split_at(8);
  if ending != magic {
    return None;
  }
  let offset = u64::from_le_bytes(offset.try_into().ok()?) as usize;
  (offset <= footer).then_some(offset)
}

pub fn decode_index<M: Message + Default>(bytes: &[u8], offset: usize) -> Option<M> {
  M::decode_length_delimited(&bytes[offset..bytes.len() - FOOTER_LEN]).ok()
}

pub struct indexed_writer {
  out: BufWriter<File>,
  path: String,
  part: String,
  offset: u64,
}

impl indexed_writer {
  pub fn create(path: &str) -> std::io::Result<Self> {
    let part = format!("{path}.part");
    Ok(indexed_writer {
      out: BufWriter::new(File::create(&part)?),
      path: path.to_string(),
      part,
      offset: 0,
    })
  }

  pub fn message(&mut self, message: &impl Message) -> std::io::Result<u32> {
    let bytes = message.encode_length_delimited_to_vec();
    self.out.write_all(&bytes)?;
    self.offset += bytes.len() as u64;
    Ok(bytes.len() as u32)
  }

  pub fn finish(mut self, index: &impl Message, magic: &magic) -> std::io::Result<()> {
    let index_at = self.offset;
    self.message(index)?;
    self.out.write_all(&index_at.to_le_bytes())?;
    self.out.write_all(magic)?;
    self.out.into_inner()?.sync_all()?;
    std::fs::rename(&self.part, &self.path)
  }
}
