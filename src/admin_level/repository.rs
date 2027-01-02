use rusqlite::{Connection, OptionalExtension};

use super::course::heading;
use super::entity::admin_level;
use geozero::ToWkt;

use super::geometry::{admin_geometry, bounding_box, envelope_of, merged_way_ids};
use super::id::admin_level_id;
use super::scale::level;
use super::sides::street_side;
use super::street_kind;
use crate::database::store::country_of_base;
use crate::database::table;

const SQL_CREATE: &str = "
  CREATE TABLE IF NOT EXISTS admin_levels (
    -- id: the osm id shifted left by one with the low bit set for a relation and clear for a way
    id INTEGER PRIMARY KEY,
    admin_level INTEGER NOT NULL,
    -- parent_id: the smallest id of the areas right above, 0 for a root, NULL until resolved; not a
    -- main parent: the others, when there are any, are in admin_levels_other_parents
    parent_id INTEGER,
    -- street_kind: position in the street_kinds of the preset of the country of the base of the
    -- kind word the name is stored without (NULL when the name starts with none)
    street_kind INTEGER,
    name VARCHAR(128) NOT NULL,
    post_code VARCHAR(12),
    -- road_ref: the osm `ref` of a street, its road number (e.g. 'BR-116'), NULL when it has none
    road_ref VARCHAR(32),
    -- two_way: 0 for a street driven only in the order of the points of wkb
    two_way INTEGER NOT NULL DEFAULT 1,
    -- street_id: the smallest id of the rows of a street kept in more than one, NULL when it is one
    street_id INTEGER,
    -- heading: where the traffic of a one way row of such a street goes, 0 north, 1 east, 2 south and
    -- 3 west
    heading INTEGER,
    -- part: the position of the row among the ones of its street with the same heading, from 1, NULL
    -- when it is the only one
    part INTEGER,
    wkb BLOB NOT NULL,
    -- merged_way_ids: zigzag delta varints where element i is the osm way of line i of wkb (NULL
    -- unless folded)
    merged_way_ids BLOB
  );
";

// the planner takes a partial index only for a query that carries its condition as a literal: a
// read below the street level says `admin_level < 12` even when a parameter already implies it
const SQL_CREATE_INDEXES: &str = "
  CREATE INDEX IF NOT EXISTS admin_levels_search_by_level_above_street
    ON admin_levels (admin_level)
    WHERE admin_level < 12;

  CREATE INDEX IF NOT EXISTS admin_levels_search_by_street_id
    ON admin_levels (street_id)
    WHERE street_id IS NOT NULL;
";

const SQL_DROP: &str = "DROP TABLE IF EXISTS admin_levels;";

pub struct admin_levels;

impl table for admin_levels {
  const CREATE: &str = SQL_CREATE;
  const INDEXES: &str = SQL_CREATE_INDEXES;
}

fn level_of(id: i64, raw: u8) -> Option<level> {
  let level = level::new(raw);
  if level.is_none() {
    eprintln!("warn: admin_levels row {id} carries level {raw}, outside the scale; skipped");
  }
  level
}

pub(crate) fn drop_table(conn: &Connection) {
  conn
    .execute_batch(SQL_DROP)
    .expect("failed to drop admin_levels");
}

pub(crate) fn street_side_at(
  row: &rusqlite::Row,
  first_column: usize,
) -> rusqlite::Result<Option<street_side>> {
  let Some(street_id) = row.get::<_, Option<i64>>(first_column)? else {
    return Ok(None);
  };
  Ok(Some(street_side {
    street_id,
    heading: row.get::<_, Option<u8>>(first_column + 1)?.and_then(heading::from_value),
    part: row.get(first_column + 2)?,
  }))
}

pub struct admin_level_geom_row {
  pub id: i64,
  pub admin_level: level,
  pub wkb: Option<admin_geometry>,
}

fn map_geom_row(row: &rusqlite::Row) -> rusqlite::Result<Option<admin_level_geom_row>> {
  let id: i64 = row.get(0)?;
  let Some(admin_level) = level_of(id, row.get(1)?) else {
    return Ok(None);
  };
  Ok(Some(admin_level_geom_row {
    id,
    admin_level,
    wkb: row.get(2)?,
  }))
}

fn by_ids<T>(
  conn: &Connection,
  sql_prefix: &str,
  ids: &[i64],
  row_of: impl FnMut(&rusqlite::Row<'_>) -> rusqlite::Result<T>,
) -> Vec<T> {
  if ids.is_empty() {
    return vec![];
  }
  let sql = format!(
    "{} ({})",
    sql_prefix.trim(),
    crate::database::placeholders_for(ids.len())
  );
  crate::database::query_by_ids(conn, &sql, ids.iter().copied(), row_of)
}

pub fn load_all_below_street(conn: &Connection) -> Vec<admin_level_geom_row> {
  const SQL_LOAD_ALL_BELOW_STREET: &str = "
    SELECT
      id,
      admin_level,
      wkb
    FROM admin_levels
    WHERE admin_level < 12
    ORDER BY admin_level ASC, wkb IS NULL ASC, id ASC
  ";

  let mut stmt = conn
    .prepare(SQL_LOAD_ALL_BELOW_STREET)
    .expect("failed to prepare load ancestors");
  stmt
    .query_map([], map_geom_row)
    .expect("failed to query ancestors")
    .filter_map(|r| r.expect("failed to read ancestor row"))
    .collect()
}

pub fn load_by_ids(conn: &Connection, ids: &[i64]) -> Vec<admin_level_geom_row> {
  const SQL_LOAD_BY_IDS: &str = "
    SELECT
      id,
      admin_level,
      wkb
    FROM admin_levels
    WHERE id IN
  ";

  by_ids(conn, SQL_LOAD_BY_IDS, ids, map_geom_row)
    .into_iter()
    .flatten()
    .collect()
}

pub struct admin_area_row {
  pub id: i64,
  pub name: String,
  pub admin_level: level,
  pub relation_id: Option<u64>,
  pub way_id: Option<u64>,
  pub wkb: Option<admin_geometry>,
}

pub fn load_full_by_ids(
  conn: &Connection,
  country: Option<&str>,
  ids: &[i64],
) -> Vec<admin_area_row> {
  const SQL_LOAD_FULL_BY_IDS: &str = "
    SELECT id, name, admin_level, wkb, street_kind
    FROM admin_levels
    WHERE id IN
  ";

  by_ids(conn, SQL_LOAD_FULL_BY_IDS, ids, |row| {
    let id: i64 = row.get(0)?;
    let osm = admin_level_id::from_raw(id as u64);
    let name = street_kind::read(row.get(1).unwrap_or_default(), row.get(4)?, country);
    Ok(level_of(id, row.get(2)?).map(|admin_level| admin_area_row {
      id,
      name,
      admin_level,
      relation_id: osm.relation_id(),
      way_id: osm.way_id(),
      wkb: row.get(3).ok().flatten(),
    }))
  })
  .into_iter()
  .flatten()
  .collect()
}

pub struct admin_meta_row {
  pub id: i64,
  pub name: String,
  pub admin_level: level,
  pub relation_id: Option<u64>,
  pub way_id: Option<u64>,
  pub post_code: Option<String>,
  pub street_side: Option<street_side>,
}

pub fn load_metadata_by_ids(
  conn: &Connection,
  country: Option<&str>,
  ids: &[i64],
) -> std::collections::HashMap<i64, admin_meta_row> {
  const SQL_LOAD_METADATA_BY_IDS: &str = "
    SELECT
      id,
      name,
      admin_level,
      post_code,
      street_kind,
      street_id,
      heading,
      part
    FROM admin_levels
    WHERE id IN
  ";

  by_ids(conn, SQL_LOAD_METADATA_BY_IDS, ids, |row| {
    let id: i64 = row.get(0)?;
    let Some(admin_level) = level_of(id, row.get(2)?) else {
      return Ok(None);
    };
    let osm = admin_level_id::from_raw(id as u64);
    Ok(Some(admin_meta_row {
      id,
      name: street_kind::read(row.get(1)?, row.get(4)?, country),
      admin_level,
      relation_id: osm.relation_id(),
      way_id: osm.way_id(),
      post_code: row.get(3)?,
      street_side: street_side_at(row, 5)?,
    }))
  })
  .into_iter()
  .flatten()
  .map(|r| (r.id, r))
  .collect()
}

pub struct street_centre_row {
  pub id: i64,
  pub street_kind: Option<u8>,
  pub name: String,
  pub country_iso_code: Option<&'static str>,
  pub cx: f64,
  pub cy: f64,
}

pub fn streets_with_centroid(conn: &Connection) -> Vec<street_centre_row> {
  const SQL_STREETS_WITH_GEOMETRY: &str = "
    SELECT id, street_kind, name, wkb
    FROM admin_levels
    WHERE admin_level = ?1
      AND wkb IS NOT NULL
    ORDER BY id
  ";

  let country_iso_code = country_of_base(conn);
  let mut stmt = conn
    .prepare(SQL_STREETS_WITH_GEOMETRY)
    .expect("failed to prepare streets with geometry");
  stmt
    .query_map([level::street.value()], |row| {
      Ok((
        row.get::<_, i64>(0)?,
        row.get::<_, Option<u8>>(1)?,
        row.get::<_, String>(2)?,
        row.get::<_, admin_geometry>(3)?,
      ))
    })
    .expect("failed to query streets")
    .filter_map(|r| {
      let (id, street_kind, name, wkb) = r.expect("failed to read street row");
      let centre = envelope_of(wkb.geometry())?.center();
      Some(street_centre_row {
        id,
        street_kind,
        name,
        country_iso_code,
        cx: centre.x(),
        cy: centre.y(),
      })
    })
    .collect()
}

pub fn geometry_by_ids(conn: &Connection, ids: &[i64]) -> Vec<(i64, admin_geometry)> {
  const SQL_GEOMETRY_BY_IDS: &str = "
    SELECT id, wkb
    FROM admin_levels
    WHERE wkb IS NOT NULL
      AND id IN
  ";

  by_ids(conn, SQL_GEOMETRY_BY_IDS, ids, |row| Ok((row.get(0)?, row.get(1)?)))
}

pub struct street_row {
  pub id: i64,
  pub street_id: i64,
  pub wkb: admin_geometry,
}

pub fn rows_of_streets(conn: &Connection, street_ids: &[i64]) -> Vec<street_row> {
  const SQL_ROWS_OF_STREETS: &str = "
    SELECT id, street_id, wkb
    FROM admin_levels
    WHERE street_id IN
  ";

  by_ids(conn, SQL_ROWS_OF_STREETS, street_ids, |row| {
    Ok(street_row {
      id: row.get(0)?,
      street_id: row.get(1)?,
      wkb: row.get(2)?,
    })
  })
}

pub fn street_ids_by_row(
  conn: &Connection,
  ids: &[i64],
) -> std::collections::HashMap<i64, i64> {
  const SQL_STREET_IDS_BY_ROW: &str = "
    SELECT id, street_id
    FROM admin_levels
    WHERE street_id IS NOT NULL
      AND id IN
  ";

  by_ids(conn, SQL_STREET_IDS_BY_ROW, ids, |row| Ok((row.get(0)?, row.get(1)?)))
    .into_iter()
    .collect()
}

pub fn set_street_sides(conn: &Connection, sides: &[(i64, Option<street_side>)]) {
  const SQL_SET_STREET_SIDE: &str = "
    UPDATE admin_levels
    SET
      street_id = ?2,
      heading   = ?3,
      part      = ?4
    WHERE id = ?1
  ";

  let tx = conn
    .unchecked_transaction()
    .expect("failed to begin transaction");
  {
    let mut stmt = tx
      .prepare(SQL_SET_STREET_SIDE)
      .expect("failed to prepare the street side update");
    for (id, side) in sides {
      stmt
        .execute(rusqlite::params![
          id,
          side.map(|side| side.street_id),
          side.and_then(|side| side.heading).map(heading::value),
          side.and_then(|side| side.part),
        ])
        .expect("failed to update the side of a street");
    }
  }
  tx.commit().expect("failed to commit transaction");
}

pub fn merged_way_ids_by_ids(
  conn: &Connection,
  ids: &[i64],
) -> std::collections::HashMap<i64, merged_way_ids> {
  const SQL_MERGED_WAY_IDS_BY_IDS: &str = "
    SELECT id, merged_way_ids
    FROM admin_levels
    WHERE merged_way_ids IS NOT NULL
      AND id IN
  ";

  by_ids(conn, SQL_MERGED_WAY_IDS_BY_IDS, ids, |row| {
    Ok((row.get(0)?, row.get(1)?))
  })
  .into_iter()
  .collect()
}

// one statement stepped per id: a window over a dense city asks for more ids than the variables
// sqlite takes in one query
fn each_geometry_of(
  conn: &Connection,
  sql: &str,
  ids: &[i64],
  mut visit: impl FnMut(i64, admin_geometry),
) {
  let mut stmt = conn
    .prepare_cached(sql)
    .expect("failed to prepare the geometry of an id");
  for &id in ids {
    let wkb = stmt
      .query_row([id], |row| row.get(0))
      .optional()
      .expect("failed to read the geometry of an id");
    if let Some(wkb) = wkb {
      visit(id, wkb);
    }
  }
}

pub fn each_geometry(conn: &Connection, ids: &[i64], visit: impl FnMut(i64, admin_geometry)) {
  const SQL_GEOMETRY_OF_ID: &str = "
    SELECT wkb
    FROM admin_levels
    WHERE id = ?1
  ";

  each_geometry_of(conn, SQL_GEOMETRY_OF_ID, ids, visit);
}

pub fn each_street_geometry(
  conn: &Connection,
  ids: &[i64],
  visit: impl FnMut(i64, admin_geometry),
) {
  const SQL_STREET_GEOMETRY_OF_ID: &str = "
    SELECT wkb
    FROM admin_levels
    WHERE id = ?1
      AND admin_level = 12
  ";

  each_geometry_of(conn, SQL_STREET_GEOMETRY_OF_ID, ids, visit);
}

pub fn boxes_by_ids(
  conn: &Connection,
  ids: &[i64],
) -> std::collections::HashMap<i64, bounding_box> {
  geometry_by_ids(conn, ids)
    .into_iter()
    .filter_map(|(id, wkb)| Some((id, envelope_of(wkb.geometry())?)))
    .collect()
}

pub fn wkt_by_ids(conn: &Connection, ids: &[i64]) -> std::collections::HashMap<i64, String> {
  geometry_by_ids(conn, ids)
    .into_iter()
    .filter_map(|(id, wkb)| Some((id, wkb.geometry().to_wkt().ok()?)))
    .collect()
}

pub struct name_row {
  pub id: i64,
  pub name: String,
  pub admin_level: level,
  pub post_code: Option<String>,
  pub road_ref: Option<String>,
  pub street_id: Option<i64>,
}

pub fn load_all_names(conn: &Connection) -> Vec<name_row> {
  const SQL_LOAD_ALL_NAMES: &str = "
    SELECT id, name, post_code, admin_level, road_ref, street_kind, street_id
    FROM admin_levels
  ";

  let country = country_of_base(conn);
  let mut stmt = conn
    .prepare(SQL_LOAD_ALL_NAMES)
    .expect("failed to prepare load all names");
  stmt
    .query_map([], |row| {
      let id: i64 = row.get(0)?;
      let post_code: Option<String> = row.get(2)?;
      let name = street_kind::read(row.get(1)?, row.get(5)?, country);
      let road_ref: Option<String> = row.get(4)?;
      let street_id: Option<i64> = row.get(6)?;
      Ok(level_of(id, row.get(3)?).map(|admin_level| name_row {
        id,
        name,
        admin_level,
        post_code,
        road_ref,
        street_id,
      }))
    })
    .expect("failed to query all names")
    .filter_map(|r| r.expect("failed to read name row"))
    .collect()
}

pub struct street_name_row {
  pub id: i64,
  pub street_kind: Option<u8>,
  pub name: String,
  pub post_code: Option<String>,
  pub road_ref: Option<String>,
  pub two_way: bool,
  pub side: Option<street_side>,
}

pub fn load_street_names(conn: &Connection) -> Vec<street_name_row> {
  const SQL_STREET_NAMES: &str = "
    SELECT
      id,
      street_kind,
      name,
      post_code,
      road_ref,
      two_way,
      street_id,
      heading,
      part
    FROM admin_levels
    WHERE admin_level = ?1
  ";

  conn
    .prepare(SQL_STREET_NAMES)
    .expect("failed to prepare the street names")
    .query_map([level::street.value()], |row| {
      Ok(street_name_row {
        id: row.get(0)?,
        street_kind: row.get(1)?,
        name: row.get(2)?,
        post_code: row.get(3)?,
        road_ref: row.get(4)?,
        two_way: row.get(5)?,
        side: street_side_at(row, 6)?,
      })
    })
    .expect("failed to query the street names")
    .map(|r| r.expect("failed to read a street name"))
    .collect()
}

pub fn relation_ids_at_level(conn: &Connection, level: level) -> Vec<u64> {
  const SQL_RELATION_IDS_AT_LEVEL: &str = "
    SELECT id >> 1
    FROM admin_levels
    WHERE admin_level = ?1
      AND admin_level < 12
      AND (id & 1) = 1
  ";

  conn
    .prepare(SQL_RELATION_IDS_AT_LEVEL)
    .expect("failed to prepare the relation ids of a level")
    .query_map([level.value()], |row| row.get::<_, u64>(0))
    .expect("failed to query the relation ids of a level")
    .map(|r| r.expect("failed to read a relation id"))
    .collect()
}

pub fn way_ids_at_level(conn: &Connection, level: level) -> Vec<u64> {
  const SQL_WAY_IDS_AT_LEVEL: &str = "
    SELECT id >> 1
    FROM admin_levels
    WHERE admin_level = ?1
      AND (id & 1) = 0
  ";

  conn
    .prepare(SQL_WAY_IDS_AT_LEVEL)
    .expect("failed to prepare the way ids of a level")
    .query_map([level.value()], |row| row.get::<_, u64>(0))
    .expect("failed to query the way ids of a level")
    .map(|r| r.expect("failed to read a way id"))
    .collect()
}

pub fn levels_present(conn: &Connection) -> Vec<level> {
  const SQL_LEVELS_PRESENT: &str = "
    SELECT DISTINCT admin_level
    FROM admin_levels
    WHERE admin_level < 12
    UNION ALL
    SELECT 12
    WHERE EXISTS (
      SELECT 1
      FROM admin_levels
      WHERE admin_level = 12
    )
    ORDER BY admin_level
  ";

  conn
    .prepare(SQL_LEVELS_PRESENT)
    .expect("failed to prepare the levels present")
    .query_map([], |row| row.get::<_, u8>(0))
    .expect("failed to query the levels present")
    .filter_map(|raw| level::new(raw.expect("failed to read a level")))
    .collect()
}

pub fn count(conn: &Connection) -> i64 {
  const SQL_COUNT: &str = "
    SELECT COUNT(*)
    FROM admin_levels
  ";

  conn
    .query_row(SQL_COUNT, [], |row| row.get::<_, i64>(0))
    .expect("failed to count admin_levels")
}

pub fn count_with_geometry(conn: &Connection) -> i64 {
  const SQL_COUNT_WITH_GEOMETRY: &str = "
    SELECT COUNT(*)
    FROM admin_levels
    WHERE wkb IS NOT NULL
  ";

  conn
    .query_row(SQL_COUNT_WITH_GEOMETRY, [], |row| row.get::<_, i64>(0))
    .expect("failed to count admin_levels with geometry")
}

pub fn id_range_with_geometry(conn: &Connection) -> (i64, i64) {
  const SQL_ID_RANGE_WITH_GEOMETRY: &str = "
    SELECT MIN(id), MAX(id)
    FROM admin_levels
    WHERE wkb IS NOT NULL
  ";

  conn
    .query_row(SQL_ID_RANGE_WITH_GEOMETRY, [], |row| {
      Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?))
    })
    .expect("failed to query id range with geometry")
}

pub fn load_wkb_page(
  conn: &Connection,
  last_id: i64,
  max_id: i64,
  limit: usize,
) -> Vec<(i64, admin_geometry)> {
  const SQL_LOAD_WKB_PAGE: &str = "
    SELECT id, wkb
    FROM admin_levels
    WHERE wkb IS NOT NULL
      AND id > ?1
      AND id <= ?2
    ORDER BY id ASC
    LIMIT ?3
  ";

  let mut stmt = conn
    .prepare_cached(SQL_LOAD_WKB_PAGE)
    .expect("failed to prepare load_wkb_page");
  stmt
    .query_map(rusqlite::params![last_id, max_id, limit as i64], |row| {
      Ok((row.get::<_, i64>(0)?, row.get::<_, admin_geometry>(1)?))
    })
    .expect("failed to query load_wkb_page")
    .map(|r| r.expect("failed to read wkb page row"))
    .collect()
}

pub fn delete_by_ids(conn: &Connection, ids: &[i64]) -> usize {
  const SQL_DELETE_BY_IDS: &str = "
    DELETE FROM admin_levels
    WHERE id IN
  ";

  if ids.is_empty() {
    return 0;
  }
  let sql = format!(
    "{} ({})",
    SQL_DELETE_BY_IDS.trim(),
    crate::database::placeholders_for(ids.len())
  );
  conn
    .execute(&sql, rusqlite::params_from_iter(ids))
    .expect("failed to delete admin_levels by ids")
}

pub fn batch_upsert(conn: &Connection, rows: &[admin_level]) -> i64 {
  upsert(conn, rows.iter().map(|row| (row, None)))
}

pub fn batch_upsert_folded(conn: &Connection, rows: &[(admin_level, Option<merged_way_ids>)]) -> i64 {
  upsert(conn, rows.iter().map(|(row, way_ids)| (row, way_ids.as_ref())))
}

fn upsert<'a>(
  conn: &Connection,
  rows: impl Iterator<Item = (&'a admin_level, Option<&'a merged_way_ids>)>,
) -> i64 {
  const SQL_UPSERT: &str = "
    INSERT INTO admin_levels (
      id,
      admin_level,
      street_kind,
      name,
      post_code,
      road_ref,
      two_way,
      wkb,
      merged_way_ids
    ) VALUES (
      ?1,
      ?2,
      ?3,
      ?4,
      ?5,
      ?6,
      ?7,
      ?8,
      ?9
    )
    ON CONFLICT (id)
    DO UPDATE SET
      street_kind    = excluded.street_kind,
      name           = excluded.name,
      post_code      = excluded.post_code,
      road_ref       = excluded.road_ref,
      two_way        = excluded.two_way,
      wkb            = excluded.wkb,
      merged_way_ids = excluded.merged_way_ids
  ";

  let tx = conn
    .unchecked_transaction()
    .expect("failed to begin transaction");
  let mut total_changes: i64 = 0;
  {
    let mut stmt = tx.prepare(SQL_UPSERT).expect("failed to prepare upsert");
    for (row, way_ids) in rows {
      let (street_kind, name) =
        street_kind::stored(&row.name, row.level, row.country_iso_code.as_deref());
      let precision = crate::presets::for_country(row.country_iso_code.as_deref()).geometry_precision;
      let changes = stmt
        .execute(rusqlite::params![
          row.id.raw(),
          row.level.value(),
          street_kind,
          name,
          row.post_code,
          row.road_ref,
          row.two_way,
          super::twkb::encode(row.wkb.geometry(), precision),
          way_ids,
        ])
        .expect("failed to upsert admin_level row");
      total_changes += changes as i64;
    }
  }
  tx.commit().expect("failed to commit transaction");
  total_changes
}
