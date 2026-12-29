use std::collections::HashMap;
use std::ffi::OsStr;
use std::path::Path;

use rusqlite::Connection;

use super::pack::{packed_base, packed_bytes};
use super::table;

pub const OSM_DATA_FILE: &str = "osm_data.sqlite3";

pub fn osm_data_path(data_path: &str) -> String {
  Path::new(data_path)
    .join(OSM_DATA_FILE)
    .to_string_lossy()
    .into_owned()
}

pub const BASE_FILE: &str = "data.sqlite3";
pub const INDEX_DIR: &str = "index.tantivy";
pub const HOUSE_NUMBERS_FILE: &str = "house_numbers.pbf";
pub const ADMIN_LEVELS_BY_LOCATION_FILE: &str = "admin_levels_by_location.pbf";
pub const FILES_BESIDE_BASE: [&str; 2] = [HOUSE_NUMBERS_FILE, ADMIN_LEVELS_BY_LOCATION_FILE];
pub const PACKED_EXTENSION: &str = "geolite";
const BASE_PAGE_SIZE: u32 = 16_384;

pub fn base_path(data_path: &str, iso: &str) -> String {
  Path::new(data_path)
    .join(iso.to_ascii_lowercase())
    .join(BASE_FILE)
    .to_string_lossy()
    .into_owned()
}

pub fn packed_path(data_path: &str, iso: &str) -> String {
  Path::new(data_path)
    .join(format!("{}.{PACKED_EXTENSION}", iso.to_ascii_lowercase()))
    .to_string_lossy()
    .into_owned()
}

pub fn is_packed_path(path: &str) -> bool {
  Path::new(path)
    .extension()
    .is_some_and(|extension| extension == PACKED_EXTENSION)
}

pub fn index_path_of(base_path: &str) -> String {
  if is_packed_path(base_path) {
    return base_path.to_string();
  }
  beside_base(base_path, INDEX_DIR)
}

pub fn house_numbers_path_of(base_path: &str) -> String {
  beside_base(base_path, HOUSE_NUMBERS_FILE)
}

pub fn admin_levels_by_location_path_of(base_path: &str) -> String {
  beside_base(base_path, ADMIN_LEVELS_BY_LOCATION_FILE)
}

pub fn bytes_of(base_path: &str, name: &str) -> Option<packed_bytes> {
  if !is_packed_path(base_path) {
    return packed_bytes::of_file(Path::new(&beside_base(base_path, name)));
  }
  let packed = packed_base::open(Path::new(base_path))?;
  let range = packed.entry(name)?;
  Some(packed.bytes(range))
}

pub fn sizes_beside_base(base_path: &str) -> u64 {
  FILES_BESIDE_BASE
    .iter()
    .filter_map(|name| std::fs::metadata(beside_base(base_path, name)).ok())
    .map(|metadata| metadata.len())
    .sum()
}

pub(super) fn beside_base(base_path: &str, name: &str) -> String {
  Path::new(base_path)
    .parent()
    .unwrap_or(Path::new(""))
    .join(name)
    .to_string_lossy()
    .into_owned()
}

#[derive(Clone)]
pub struct base_files {
  pub iso: String,
  pub sqlite: String,
  pub index: String,
}

impl base_files {
  pub fn of(sqlite: &str) -> Self {
    let absolute = std::path::absolute(sqlite)
      .map(|path| path.to_string_lossy().into_owned())
      .unwrap_or_else(|_| sqlite.to_string());
    let iso = iso_of_base(&absolute).unwrap_or_else(|| {
      Path::new(sqlite)
        .file_stem()
        .and_then(OsStr::to_str)
        .unwrap_or("base")
        .to_string()
    });
    base_files {
      iso,
      index: index_path_of(sqlite),
      sqlite: sqlite.to_string(),
    }
  }

  pub fn label(&self) -> String {
    label_of(&self.sqlite)
  }

  pub fn is_named_by_country(&self) -> bool {
    iso_of_name(&self.iso).is_some()
  }

  pub fn is_sealed(&self) -> bool {
    super::is_sealed(&self.sqlite)
  }

  pub fn is_packed(&self) -> bool {
    is_packed_path(&self.sqlite)
  }
}

pub fn label_of(path: &str) -> String {
  let name = file_name_of(path);
  if is_packed_path(path) {
    return name;
  }
  match Path::new(path).parent().and_then(iso_of_folder) {
    Some(iso) => format!("{iso}/{name}"),
    None => name,
  }
}

fn iso_of_name(name: &str) -> Option<String> {
  let is_iso = name.len() == 2 && name.bytes().all(|b| b.is_ascii_lowercase());
  is_iso.then(|| name.to_string())
}

fn iso_of_folder(folder: &Path) -> Option<String> {
  iso_of_name(folder.file_name()?.to_str()?)
}

pub fn iso_of_base(path: &str) -> Option<String> {
  if is_packed_path(path) {
    return iso_of_name(Path::new(path).file_stem()?.to_str()?);
  }
  let path = Path::new(path);
  if path.file_name()?.to_str()? != BASE_FILE {
    return None;
  }
  iso_of_folder(path.parent()?)
}

pub fn country_of_base(conn: &Connection) -> Option<&'static str> {
  crate::presets::iso_key(&iso_of_base(conn.path()?)?)
}

pub fn bases(data_path: &str) -> Vec<base_files> {
  let Ok(entries) = std::fs::read_dir(data_path) else {
    return vec![];
  };
  let mut found: Vec<base_files> = entries
    .flatten()
    .filter_map(|entry| {
      let path = entry.path();
      let sqlite = if path.is_dir() { path.join(BASE_FILE) } else { path };
      if !sqlite.is_file() {
        return None;
      }
      let path = sqlite.to_string_lossy().into_owned();
      iso_of_base(&path).map(|iso| base_files {
        iso,
        index: index_path_of(&path),
        sqlite: path,
      })
    })
    .collect();
  // a build cut short between the pack and the removal of the folder leaves both shapes of one
  // country: the packed one is the base, the folder is a leftover
  found.sort_by(|a, b| a.iso.cmp(&b.iso).then(b.is_packed().cmp(&a.is_packed())));
  found.dedup_by(|later, first| later.iso == first.iso);
  found
}

pub fn open_ledger(data_path: &str) -> Connection {
  let conn = super::open_writable(&osm_data_path(data_path), None);
  crate::osm_pbf_file::osm_pbf_files::create_table(&conn);
  conn
}

pub fn open_osm_data(data_path: &str) -> Connection {
  let conn = open_ledger(data_path);
  crate::osm_pbf_file::osm_pbf_blob_chunks::create_table(&conn);
  crate::osm_node::osm_nodes::create_table(&conn);
  crate::osm_way::osm_ways::create_table(&conn);
  crate::osm_relation::osm_relations::create_table(&conn);
  conn
}

// one process at a time writes the osm data of a data path: a second writer meets the lock of the
// first on a probe connection and is told so, instead of a `database is locked` deep in a stage
pub fn open_osm_data_write(data_path: &str) -> Connection {
  let probe = Connection::open(osm_data_path(data_path)).expect("failed to open osm_data");
  match probe.execute_batch("BEGIN IMMEDIATE") {
    Ok(()) => probe
      .execute_batch("ROLLBACK")
      .expect("failed to release the osm_data probe"),
    Err(rusqlite::Error::SqliteFailure(error, _))
      if matches!(
        error.code,
        rusqlite::ErrorCode::DatabaseBusy | rusqlite::ErrorCode::DatabaseLocked
      ) =>
    {
      eprintln!(
        "\x1b[1;31merror\x1b[0m: {OSM_DATA_FILE} is being written by another geolite process — one process at a time writes the osm data of a data path"
      );
      std::process::exit(1);
    }
    Err(error) => panic!("failed to probe osm_data for a writer: {error}"),
  }
  drop(probe);
  open_osm_data(data_path)
}

pub fn open_base_write(path: &str) -> Connection {
  let conn = super::open_writable(path, Some(BASE_PAGE_SIZE));
  crate::admin_level::admin_levels::create_table(&conn);
  crate::admin_level_hierarchy::admin_levels_other_parents::create_table(&conn);
  conn
}

pub fn open_base_readonly(path: &str) -> Connection {
  super::open_readonly(path)
}

pub fn open_base_immutable(path: &str) -> Connection {
  super::open_immutable(path)
}

// a base is attached to a source connection one at a time: the ledger counts the rows of a file
// through the chunks of its osm_data, and every base of the source has to be asked
pub fn attach_base(conn: &Connection, path: &str) {
  let canonical = std::fs::canonicalize(path)
    .map(|p| p.to_string_lossy().into_owned())
    .unwrap_or_else(|_| path.to_string());
  conn
    .execute("ATTACH DATABASE ?1 AS base", [&format!("file:{canonical}?mode=ro")])
    .expect("failed to attach a base");
}

pub fn detach_base(conn: &Connection) {
  conn
    .execute_batch("DETACH DATABASE base")
    .expect("failed to detach a base");
}

pub fn pack_base(data_path: &str, base: &base_files) -> (base_files, u64) {
  let packed = packed_path(data_path, &base.iso);
  let bytes = super::pack::pack(&base.sqlite, &base.index, &packed);
  remove_base(base);
  (base_files::of(&packed), bytes)
}

pub fn seal_bases(bases: &[base_files]) {
  let mut sealed: Vec<String> = Vec::new();
  for base in bases {
    super::seal_path(&base.sqlite);
    sealed.push(base.label());
  }
  println!("\x1b[1;32msealed\x1b[0m {} — read-only", sealed.join(", "));
}

pub fn file_name_of(path: &str) -> String {
  Path::new(path)
    .file_name()
    .and_then(OsStr::to_str)
    .unwrap_or(path)
    .to_string()
}

pub fn remove_base(base: &base_files) {
  for suffix in ["", "-wal", "-shm"] {
    let p = format!("{}{suffix}", base.sqlite);
    if Path::new(&p).exists() {
      std::fs::remove_file(&p).expect("failed to remove a base file");
    }
  }
  if base.is_packed() {
    return;
  }
  for name in FILES_BESIDE_BASE {
    remove_beside_base(&base.sqlite, name);
  }
  if Path::new(&base.index).exists() {
    std::fs::remove_dir_all(&base.index).expect("failed to remove the index of a base");
  }
  if let Some(folder) = Path::new(&base.sqlite).parent() {
    let _ = std::fs::remove_dir(folder);
  }
}

pub fn remove_admin_levels_by_location(base_path: &str) {
  remove_beside_base(base_path, ADMIN_LEVELS_BY_LOCATION_FILE);
}

fn remove_beside_base(base_path: &str, name: &str) {
  let path = beside_base(base_path, name);
  if Path::new(&path).exists() {
    std::fs::remove_file(&path).expect("failed to remove a file of a base");
  }
}

pub fn remove_osm_data_files(data_path: &str) -> u64 {
  let sibling = osm_data_path(data_path);
  let mut bytes = 0u64;
  for suffix in ["", "-wal", "-shm"] {
    let p = format!("{sibling}{suffix}");
    if Path::new(&p).exists() {
      bytes += std::fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
      std::fs::remove_file(&p).expect("failed to remove an osm_data file");
    }
  }
  bytes
}

// the rows of one file leave the shared osm_data: the elements through the chunks they point at,
// the chunks themselves when the chunk index goes too. no vacuum: the pages are reused by the
// extraction that follows, and a vacuum would rewrite every other source
pub fn destroy_source(conn: &Connection, file_id: u32, osm_pbf_blob_chunks: bool) {
  let tx = conn
    .unchecked_transaction()
    .expect("failed to begin transaction");
  crate::osm_node::repository::delete_by_file_id(&tx, file_id);
  crate::osm_way::repository::delete_by_file_id(&tx, file_id);
  crate::osm_relation::repository::delete_by_file_id(&tx, file_id);
  if osm_pbf_blob_chunks {
    crate::osm_pbf_file::blob_index::delete_by_file_id(&tx, file_id);
  }
  tx.commit().expect("failed to commit");
}

pub fn destroy_base(path: &str, admin_levels: bool, house_numbers: bool) {
  if admin_levels || house_numbers {
    remove_beside_base(path, HOUSE_NUMBERS_FILE);
  }
  if admin_levels {
    remove_admin_levels_by_location(path);
  }
  {
    let conn = open_base_write(path);
    if admin_levels {
      crate::admin_level_hierarchy::repository::drop_table(&conn);
      crate::admin_level::repository::drop_table(&conn);
    }
    conn.execute_batch("VACUUM;").expect("failed to vacuum");
  }
  open_base_write(path);
}

// the bases a source writes: one connection per country, opened on the first row of that country
// and never attached, so the ten attachments sqlite allows are never in the way; a base a build
// sealed takes no row
pub struct base_pool<'a> {
  data_path: &'a str,
  open: HashMap<&'static str, Connection>,
  touched: Vec<&'static str>,
  sealed: Vec<&'static str>,
}

impl<'a> base_pool<'a> {
  pub fn new(data_path: &'a str) -> Self {
    base_pool {
      data_path,
      open: HashMap::new(),
      touched: Vec::new(),
      sealed: Vec::new(),
    }
  }

  pub fn conn_for(&mut self, iso: &str) -> Option<&Connection> {
    let key = crate::presets::iso_key(iso).expect("the country of a row has a boundary");
    if self.sealed.contains(&key) {
      return None;
    }
    if !self.open.contains_key(key) {
      let path = base_path(self.data_path, key);
      if Path::new(&packed_path(self.data_path, key)).is_file() || super::is_sealed(&path) {
        self.sealed.push(key);
        return None;
      }
      if let Some(folder) = Path::new(&path).parent() {
        std::fs::create_dir_all(folder).expect("failed to create the folder of a base");
      }
      self.open.insert(key, open_base_write(&path));
      self.touched.push(key);
    }
    self.open.get(key)
  }

  pub fn touched(&self) -> &[&'static str] {
    &self.touched
  }

  pub fn open_bases(&self) -> impl Iterator<Item = (&'static str, &Connection)> {
    self.touched.iter().map(|iso| (*iso, &self.open[iso]))
  }

  // the bases already on disk, the ones a resume reads what it has from
  pub fn on_disk(&self) -> Vec<base_files> {
    bases(self.data_path)
  }

  // the bases on disk a source may still write
  pub fn writable_on_disk(&self) -> Vec<base_files> {
    bases(self.data_path)
      .into_iter()
      .filter(|base| !base.is_sealed())
      .collect()
  }
}
