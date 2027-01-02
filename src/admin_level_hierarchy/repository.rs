use rusqlite::Connection;
use std::collections::{HashMap, HashSet};

use super::entity::{hierarchy_edges, node};
use super::street_merge::IDS_PER_READ;
use crate::admin_level::repository::street_side_at;
use crate::admin_level::{level, street_kind};
use crate::database::table;

const SQL_CREATE: &str = "
  CREATE TABLE IF NOT EXISTS admin_levels_other_parents (
    admin_level_id INTEGER NOT NULL REFERENCES admin_levels(id) ON DELETE CASCADE,
    parent_id INTEGER NOT NULL,
    PRIMARY KEY (admin_level_id, parent_id)
  ) WITHOUT ROWID;
";

const SQL_DROP: &str = "DROP TABLE IF EXISTS admin_levels_other_parents;";

pub const ROOT_PARENT: i64 = 0;

pub struct admin_levels_other_parents;

impl table for admin_levels_other_parents {
  const CREATE: &str = SQL_CREATE;
}

pub(crate) fn drop_table(conn: &Connection) {
  conn
    .execute_batch(SQL_DROP)
    .expect("failed to drop admin_levels_other_parents");
}

pub fn clear(conn: &Connection) {
  const SQL_CLEAR: &str = "
    UPDATE admin_levels
    SET parent_id = NULL
    WHERE parent_id IS NOT NULL;
    DELETE FROM admin_levels_other_parents;
  ";

  conn
    .execute_batch(SQL_CLEAR)
    .expect("failed to clear the parents");
}

pub fn count(conn: &Connection) -> i64 {
  const SQL_COUNT: &str = "
    SELECT
      (SELECT COUNT(parent_id) FROM admin_levels)
      + (SELECT COUNT(*) FROM admin_levels_other_parents)
  ";

  conn
    .query_row(SQL_COUNT, [], |row| row.get(0))
    .expect("failed to count the edges")
}

pub fn any(conn: &Connection) -> bool {
  const SQL_ANY: &str = "
    SELECT EXISTS (
      SELECT 1
      FROM admin_levels
      WHERE parent_id IS NOT NULL
    )
  ";

  conn
    .query_row(SQL_ANY, [], |row| row.get(0))
    .expect("failed to look for an edge")
}

pub fn pending_total(conn: &Connection) -> i64 {
  const SQL_PENDING_TOTAL: &str = "
    SELECT COUNT(*)
    FROM admin_levels
    WHERE parent_id IS NULL
  ";

  conn
    .query_row(SQL_PENDING_TOTAL, [], |row| row.get::<_, i64>(0))
    .expect("failed to query pending total")
}

fn ids_at_level(conn: &Connection, sql: &str, of: level) -> Vec<i64> {
  let mut stmt = conn
    .prepare(sql)
    .expect("failed to prepare the ids of a level");
  stmt
    .query_map([of.value()], |row| row.get::<_, i64>(0))
    .expect("failed to query the ids of a level")
    .map(|r| r.expect("failed to read an id of a level"))
    .collect()
}

pub fn pending_street_ids(conn: &Connection) -> Vec<i64> {
  const SQL_PENDING_STREET_IDS: &str = "
    SELECT id
    FROM admin_levels
    WHERE admin_level = ?1
      AND parent_id IS NULL
    ORDER BY id ASC
  ";

  ids_at_level(conn, SQL_PENDING_STREET_IDS, level::street)
}

pub fn childless_country_ids(conn: &Connection) -> Vec<i64> {
  const SQL_CHILDLESS_COUNTRY_IDS: &str = "
    SELECT id
    FROM admin_levels
    WHERE admin_level = ?1
      AND admin_level < 12
      AND id NOT IN (
        SELECT parent_id
        FROM admin_levels
        WHERE parent_id IS NOT NULL
        UNION
        SELECT parent_id
        FROM admin_levels_other_parents
      )
    ORDER BY id ASC
  ";

  ids_at_level(conn, SQL_CHILDLESS_COUNTRY_IDS, level::country)
}

pub fn parentless_street_ids(conn: &Connection) -> Vec<i64> {
  const SQL_PARENTLESS_STREET_IDS: &str = "
    SELECT id
    FROM admin_levels
    WHERE admin_level = ?1
      AND (parent_id IS NULL OR parent_id = 0)
    ORDER BY id ASC
  ";

  ids_at_level(conn, SQL_PARENTLESS_STREET_IDS, level::street)
}

fn for_each_edge(conn: &Connection, mut visit: impl FnMut(i64, i64)) {
  const SQL_EDGES: &str = "
    SELECT id, parent_id
    FROM admin_levels
    WHERE parent_id IS NOT NULL
    UNION ALL
    SELECT admin_level_id, parent_id
    FROM admin_levels_other_parents
  ";

  let mut stmt = conn
    .prepare(SQL_EDGES)
    .expect("failed to prepare the edges");
  let mut rows = stmt.query([]).expect("failed to query the edges");
  while let Some(row) = rows.next().expect("failed to read an edge") {
    visit(
      row.get(0).expect("failed to read a child"),
      row.get(1).expect("failed to read a parent"),
    );
  }
}

pub fn load_children_by_parent(conn: &Connection) -> HashMap<i64, Vec<i64>> {
  let mut children: HashMap<i64, Vec<i64>> = HashMap::new();
  for_each_edge(conn, |child, parent| children.entry(parent).or_default().push(child));
  children
}

pub fn load_nodes(conn: &Connection, country: Option<&str>, ids: &[i64]) -> Vec<node> {
  const SQL_LOAD_NODES: &str = "
    SELECT
      id,
      admin_level,
      name,
      street_kind,
      street_id,
      heading,
      part
    FROM admin_levels
    WHERE id IN
  ";

  let suffixes = crate::presets::for_country(country).street_suffixes;
  let mut nodes: Vec<node> = ids
    .chunks(IDS_PER_READ)
    .flat_map(|chunk| {
      let sql = format!(
        "{} ({})",
        SQL_LOAD_NODES.trim(),
        crate::database::placeholders_for(chunk.len())
      );
      crate::database::query_by_ids(conn, &sql, chunk.iter().copied(), |row| {
        let id: i64 = row.get(0)?;
        let raw: u8 = row.get(1)?;
        let name = street_kind::read(row.get(2)?, row.get(3)?, country);
        let name = match street_side_at(row, 4)? {
          Some(side) => side.named(&name, &suffixes),
          None => name,
        };
        Ok(level::new(raw).map(|level| node { id, level, name }))
      })
    })
    .flatten()
    .collect();
  nodes.sort_by(|a, b| (a.level.value(), &a.name, a.id).cmp(&(b.level.value(), &b.name, b.id)));
  nodes
}

// the edges reachable upward from the ids, one query per layer up to the roots; an area without
// a parent_id is absent from the map, which `paths_of` reads as a root
pub fn ancestry_of(conn: &Connection, ids: &[i64]) -> HashMap<i64, Vec<i64>> {
  const SQL_PARENT_OF: &str = "
    SELECT id, parent_id
    FROM admin_levels
    WHERE parent_id IS NOT NULL
      AND id IN
  ";
  const SQL_OTHER_PARENTS_OF: &str = "
    SELECT admin_level_id, parent_id
    FROM admin_levels_other_parents
    WHERE admin_level_id IN
  ";

  let mut edges: HashMap<i64, Vec<i64>> = HashMap::new();
  let mut visited: HashSet<i64> = HashSet::new();
  let mut frontier: Vec<i64> = ids.to_vec();
  frontier.sort_unstable();
  frontier.dedup();
  while !frontier.is_empty() {
    visited.extend(frontier.iter().copied());
    let placeholders = crate::database::placeholders_for(frontier.len());
    let rows: Vec<(i64, i64)> = [SQL_PARENT_OF, SQL_OTHER_PARENTS_OF]
      .iter()
      .flat_map(|sql| {
        crate::database::query_by_ids(
          conn,
          &format!("{} ({placeholders})", sql.trim()),
          frontier.iter().copied(),
          |row| Ok((row.get(0)?, row.get(1)?)),
        )
      })
      .collect();
    let mut next: Vec<i64> = Vec::new();
    for (child, parent) in rows {
      let parents = edges.entry(child).or_default();
      if parent != ROOT_PARENT {
        parents.push(parent);
        if !visited.contains(&parent) {
          next.push(parent);
        }
      }
    }
    next.sort_unstable();
    next.dedup();
    frontier = next;
  }
  for parents in edges.values_mut() {
    parents.sort_unstable();
  }
  edges
}

pub fn load_all_edges(conn: &Connection) -> HashMap<i64, Vec<i64>> {
  let mut edges: HashMap<i64, Vec<i64>> = HashMap::new();
  for_each_edge(conn, |child, parent| {
    let parents = edges.entry(child).or_default();
    if parent != ROOT_PARENT {
      parents.push(parent);
    }
  });
  for parents in edges.values_mut() {
    parents.sort_unstable();
  }
  edges
}

pub fn replace_parents(conn: &Connection, rows: &[hierarchy_edges]) {
  const SQL_SET_PARENT: &str = "
    UPDATE admin_levels
    SET parent_id = ?2
    WHERE id = ?1
  ";
  const SQL_DELETE_OTHER_PARENTS: &str = "
    DELETE FROM admin_levels_other_parents
    WHERE admin_level_id = ?1
  ";
  const SQL_INSERT_OTHER_PARENT: &str = "
    INSERT OR IGNORE INTO admin_levels_other_parents (
      admin_level_id,
      parent_id
    ) VALUES (
      ?1,
      ?2
    )
  ";

  if rows.is_empty() {
    return;
  }
  let tx = conn
    .unchecked_transaction()
    .expect("failed to begin transaction");
  {
    let mut set_parent = tx
      .prepare(SQL_SET_PARENT)
      .expect("failed to prepare the parent update");
    let mut delete_others = tx
      .prepare(SQL_DELETE_OTHER_PARENTS)
      .expect("failed to prepare the other parents delete");
    let mut insert_other = tx
      .prepare(SQL_INSERT_OTHER_PARENT)
      .expect("failed to prepare the other parent insert");
    for row in rows {
      let smallest = row.parents.iter().copied().min().unwrap_or(ROOT_PARENT);
      set_parent
        .execute([row.admin_level_id, smallest])
        .expect("failed to set the parent");
      delete_others
        .execute([row.admin_level_id])
        .expect("failed to delete the other parents");
      for &parent in row.parents.iter().filter(|&&parent| parent != smallest) {
        insert_other
          .execute([row.admin_level_id, parent])
          .expect("failed to insert another parent");
      }
    }
  }
  tx.commit().expect("failed to commit");
}
