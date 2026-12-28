use std::collections::HashMap;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::ops::{Deref, Range};
use std::path::Path;
use std::sync::Arc;

use rusqlite::Connection;
use serde::{Deserialize, Serialize};

pub const MAGIC: &[u8; 8] = b"GEOLITE1";
const FOOTER_LEN: usize = 24;

#[derive(Serialize, Deserialize)]
struct entry {
  name: String,
  offset: u64,
  len: u64,
}

pub fn pack(sqlite: &str, house_numbers: &str, index_dir: &str, out: &str) -> u64 {
  let pages = fold_journal_into_pages(sqlite);
  let part = format!("{out}.part");
  let mut writer =
    BufWriter::new(File::create(&part).expect("failed to create the packed base"));
  let mut source = File::open(sqlite).expect("failed to open the base to pack");
  std::io::copy(&mut source, &mut writer).expect("failed to copy the pages of the base");
  let mut toc: Vec<entry> = Vec::new();
  let mut offset = pages;
  let house_numbers = Path::new(house_numbers);
  let index = index_files(index_dir)
    .into_iter()
    .map(|name| (Path::new(index_dir).join(&name), name));
  let files = house_numbers
    .is_file()
    .then(|| (house_numbers.to_path_buf(), super::store::HOUSE_NUMBERS_FILE.to_string()))
    .into_iter()
    .chain(index);
  for (path, name) in files {
    let mut file = File::open(path).expect("failed to open a file of the base to pack");
    let len = std::io::copy(&mut file, &mut writer).expect("failed to copy a file of the base");
    toc.push(entry { name, offset, len });
    offset += len;
  }
  let toc_bytes = serde_json::to_vec(&toc).expect("failed to encode the table of contents");
  writer
    .write_all(&toc_bytes)
    .and_then(|()| writer.write_all(&offset.to_le_bytes()))
    .and_then(|()| writer.write_all(&(toc_bytes.len() as u64).to_le_bytes()))
    .and_then(|()| writer.write_all(MAGIC))
    .expect("failed to write the table of contents");
  let file = writer
    .into_inner()
    .expect("failed to flush the packed base");
  file.sync_all().expect("failed to sync the packed base");
  drop(file);
  std::fs::rename(&part, out).expect("failed to name the packed base");
  offset + toc_bytes.len() as u64 + FOOTER_LEN as u64
}

fn fold_journal_into_pages(sqlite: &str) -> u64 {
  const SQL_FOLD_JOURNAL: &str = "
    PRAGMA wal_checkpoint(TRUNCATE);
    PRAGMA journal_mode=DELETE;
  ";
  const SQL_PAGE_COUNT: &str = "PRAGMA page_count";
  const SQL_PAGE_SIZE: &str = "PRAGMA page_size";

  let conn = Connection::open(sqlite).expect("failed to open the base to pack");
  conn
    .execute_batch(SQL_FOLD_JOURNAL)
    .expect("failed to fold the journal of the base");
  let page_count: u64 = conn
    .query_row(SQL_PAGE_COUNT, [], |r| r.get(0))
    .expect("failed to count the pages of the base");
  let page_size: u64 = conn
    .query_row(SQL_PAGE_SIZE, [], |r| r.get(0))
    .expect("failed to read the page size of the base");
  drop(conn);
  let pages = page_count * page_size;
  let on_disk = std::fs::metadata(sqlite)
    .map(|m| m.len())
    .expect("failed to measure the base");
  assert_eq!(
    pages, on_disk,
    "{sqlite} is more than its pages: {on_disk} bytes on disk, {pages} in pages"
  );
  pages
}

fn index_files(index_dir: &str) -> Vec<String> {
  let mut names: Vec<String> = std::fs::read_dir(index_dir)
    .expect("failed to list the index")
    .flatten()
    .filter(|entry| entry.path().is_file())
    .filter_map(|entry| entry.file_name().to_str().map(str::to_string))
    .filter(|name| !name.ends_with(".lock"))
    .collect();
  names.sort();
  names
}

pub struct packed_base {
  map: Arc<memmap2::Mmap>,
  entries: HashMap<String, Range<usize>>,
}

impl packed_base {
  pub fn open(path: &Path) -> Option<packed_base> {
    let file = File::open(path).ok()?;
    if !file.metadata().ok()?.is_file() {
      return None;
    }
    // SAFETY: a packed base is sealed by the build that wrote it and never written again, so the
    // mapping reads a file that does not change under it
    let map = unsafe { memmap2::Mmap::map(&file) }.ok()?;
    let entries = read_toc(&map)?;
    Some(packed_base {
      map: Arc::new(map),
      entries,
    })
  }

  pub fn entry(&self, name: &str) -> Option<Range<usize>> {
    self.entries.get(name).cloned()
  }

  pub fn bytes(&self, range: Range<usize>) -> packed_bytes {
    packed_bytes {
      map: self.map.clone(),
      range,
    }
  }
}

fn read_toc(map: &[u8]) -> Option<HashMap<String, Range<usize>>> {
  let end = map.len();
  if end < FOOTER_LEN || &map[end - MAGIC.len()..] != MAGIC {
    return None;
  }
  let toc_offset = u64::from_le_bytes(map[end - 24..end - 16].try_into().ok()?) as usize;
  let toc_len = u64::from_le_bytes(map[end - 16..end - 8].try_into().ok()?) as usize;
  let toc: Vec<entry> =
    serde_json::from_slice(map.get(toc_offset..toc_offset.checked_add(toc_len)?)?).ok()?;
  toc
    .into_iter()
    .map(|entry| {
      let start = entry.offset as usize;
      let end = start.checked_add(entry.len as usize)?;
      (end <= toc_offset).then_some((entry.name, start..end))
    })
    .collect()
}

pub struct packed_bytes {
  map: Arc<memmap2::Mmap>,
  range: Range<usize>,
}

impl packed_bytes {
  pub fn of_file(path: &Path) -> Option<packed_bytes> {
    let file = File::open(path).ok()?;
    // SAFETY: the file is replaced by a rename or appended to, never rewritten in place, and the
    // bytes an append cuts are the index, which a reader holds decoded
    let map = Arc::new(unsafe { memmap2::Mmap::map(&file) }.ok()?);
    let range = 0..map.len();
    Some(packed_bytes { map, range })
  }

  pub fn slice(&self, range: Range<usize>) -> packed_bytes {
    let start = self.range.start + range.start;
    let end = self.range.start + range.end;
    assert!(end <= self.range.end, "a read past the end of an index file");
    packed_bytes {
      map: self.map.clone(),
      range: start..end,
    }
  }
}

impl Deref for packed_bytes {
  type Target = [u8];

  fn deref(&self) -> &[u8] {
    &self.map[self.range.clone()]
  }
}

// SAFETY: the bytes live in the mapping the Arc keeps alive, at an address that never moves
unsafe impl stable_deref_trait::StableDeref for packed_bytes {}
