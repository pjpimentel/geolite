use rusqlite::Connection;
use std::collections::{HashMap, HashSet};

use super::entity::{hierarchy_edges, node};
use crate::admin_level::{level, street_kind};
use crate::database::table;

const SQL_CREATE: &str = "
  CREATE TABLE IF NOT EXISTS admin_levels_hierarchy (
    admin_level_id INTEGER NOT NULL REFERENCES admin_levels(id) ON DELETE CASCADE,
    -- parent_id: 0 for a root, an area under no other (no admin_levels row has id 0)
    parent_id INTEGER NOT NULL,
    PRIMARY KEY (admin_level_id, parent_id)
  ) WITHOUT ROWID;
";

const SQL_CREATE_INDEXES: &str = "
  CREATE INDEX IF NOT EXISTS admin_levels_hierarchy_search_by_parent
    ON admin_levels_hierarchy (parent_id, admin_level_id);
";

const SQL_DROP: &str = "DROP TABLE IF EXISTS admin_levels_hierarchy;";

const ROOT_PARENT: i64 = 0;

const SQL_INSERT_EDGE: &str = "
  INSERT OR IGNORE INTO admin_levels_hierarchy (
    admin_level_id,
    parent_id
  ) VALUES (
    ?1,
    ?2
  );
";

pub struct admin_levels_hierarchy;

impl table for admin_levels_hierarchy {
  const CREATE: &str = SQL_CREATE;
  const INDEXES: &str = SQL_CREATE_INDEXES;
}

pub(crate) fn drop_table(conn: &Connection) {
  conn
    .execute_batch(SQL_DROP)
    .expect("failed to drop admin_levels_hierarchy");
}

pub fn destroy(conn: &Connection) {
  drop_table(conn);
  admin_levels_hierarchy::create_table(conn);
}

pub fn count(conn: &Connection) -> i64 {
  const SQL_COUNT: &str = "
    SELECT COUNT(*) FROM admin_levels_hierarchy
  ";

  conn
    .query_row(SQL_COUNT, [], |row| row.get(0))
    .expect("failed to count admin_levels_hierarchy")
}

pub fn pending_total(conn: &Connection) -> i64 {
  const SQL_PENDING_TOTAL: &str = "
    SELECT COUNT(*)
    FROM admin_levels al
    WHERE NOT EXISTS (
      SELECT 1
      FROM admin_levels_hierarchy h
      WHERE h.admin_level_id = al.id
    )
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
    SELECT al.id
    FROM admin_levels al
    WHERE al.admin_level = ?1
      AND NOT EXISTS (
        SELECT 1
        FROM admin_levels_hierarchy h
        WHERE h.admin_level_id = al.id
      )
    ORDER BY al.id ASC
  ";

  ids_at_level(conn, SQL_PENDING_STREET_IDS, level::street)
}

pub fn childless_country_ids(conn: &Connection) -> Vec<i64> {
  const SQL_CHILDLESS_COUNTRY_IDS: &str = "
    SELECT al.id
    FROM admin_levels al
    WHERE al.admin_level = ?1
      AND al.admin_level < 12
      AND NOT EXISTS (
        SELECT 1
        FROM admin_levels_hierarchy h
        WHERE h.parent_id = al.id
      )
    ORDER BY al.id ASC
  ";

  ids_at_level(conn, SQL_CHILDLESS_COUNTRY_IDS, level::country)
}

pub fn parentless_street_ids(conn: &Connection) -> Vec<i64> {
  const SQL_PARENTLESS_STREET_IDS: &str = "
    SELECT al.id
    FROM admin_levels al
    WHERE al.admin_level = ?1
      AND NOT EXISTS (
        SELECT 1
        FROM admin_levels_hierarchy h
        WHERE h.admin_level_id = al.id
          AND h.parent_id <> 0
      )
    ORDER BY al.id ASC
  ";

  ids_at_level(conn, SQL_PARENTLESS_STREET_IDS, level::street)
}

pub fn children_count_by_parent(conn: &Connection) -> HashMap<i64, usize> {
  const SQL_CHILDREN_COUNT_BY_PARENT: &str = "
    SELECT parent_id, COUNT(*)
    FROM admin_levels_hierarchy
    WHERE parent_id <> 0
    GROUP BY parent_id
  ";

  conn
    .prepare(SQL_CHILDREN_COUNT_BY_PARENT)
    .expect("failed to prepare the children count by parent")
    .query_map([], |row| Ok((row.get::<_, i64>(0)?, row.get::<_, usize>(1)?)))
    .expect("failed to query the children count by parent")
    .map(|r| r.expect("failed to read a children count"))
    .collect()
}

pub fn roots(conn: &Connection, country: Option<&str>) -> Vec<node> {
  nodes_under(conn, country, ROOT_PARENT)
}

pub fn children_of(conn: &Connection, country: Option<&str>, parent_id: i64) -> Vec<node> {
  nodes_under(conn, country, parent_id)
}

fn nodes_under(conn: &Connection, country: Option<&str>, parent_id: i64) -> Vec<node> {
  const SQL_NODES_UNDER: &str = "
    SELECT al.id, al.admin_level, al.name, al.street_kind
    FROM admin_levels al
    WHERE al.id IN (
      SELECT admin_level_id
      FROM admin_levels_hierarchy
      WHERE parent_id = ?1
    )
  ";

  let mut stmt = conn
    .prepare(SQL_NODES_UNDER)
    .expect("failed to prepare nodes under a parent");
  let mut nodes: Vec<node> = stmt
    .query_map([parent_id], |row| {
      let id: i64 = row.get(0)?;
      let raw: u8 = row.get(1)?;
      let name = street_kind::read(row.get(2)?, row.get(3)?, country);
      Ok(level::new(raw).map(|level| node { id, level, name }))
    })
    .expect("failed to query nodes under a parent")
    .filter_map(|r| r.expect("failed to read a node"))
    .collect();
  nodes.sort_by(|a, b| (a.level.value(), &a.name, a.id).cmp(&(b.level.value(), &b.name, b.id)));
  nodes
}

#[allow(dead_code)]
pub fn parents_of(conn: &Connection, id: i64) -> Vec<i64> {
  const SQL_PARENTS_OF: &str = "
    SELECT parent_id
    FROM admin_levels_hierarchy
    WHERE admin_level_id = ?1
      AND parent_id <> 0
    ORDER BY parent_id ASC
  ";

  let mut stmt = conn
    .prepare(SQL_PARENTS_OF)
    .expect("failed to prepare parents of an area");
  stmt
    .query_map([id], |row| row.get::<_, i64>(0))
    .expect("failed to query parents of an area")
    .map(|r| r.expect("failed to read a parent id"))
    .collect()
}

// the edges reachable upward from the ids, one query per layer up to the roots; an area without
// a row is absent from the map, which `paths_of` reads as a root
pub fn ancestry_of(conn: &Connection, ids: &[i64]) -> HashMap<i64, Vec<i64>> {
  const SQL_EDGES_OF: &str = "
    SELECT admin_level_id, parent_id
    FROM admin_levels_hierarchy
    WHERE admin_level_id IN
  ";

  let mut edges: HashMap<i64, Vec<i64>> = HashMap::new();
  let mut visited: HashSet<i64> = HashSet::new();
  let mut frontier: Vec<i64> = ids.to_vec();
  frontier.sort_unstable();
  frontier.dedup();
  while !frontier.is_empty() {
    visited.extend(frontier.iter().copied());
    let sql = format!(
      "{} ({})",
      SQL_EDGES_OF.trim(),
      crate::database::placeholders_for(frontier.len())
    );
    let rows: Vec<(i64, i64)> =
      crate::database::query_by_ids(conn, &sql, frontier.iter().copied(), |row| {
        Ok((row.get(0)?, row.get(1)?))
      });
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
  const SQL_LOAD_ALL_EDGES: &str = "
    SELECT admin_level_id, parent_id
    FROM admin_levels_hierarchy
    ORDER BY admin_level_id ASC, parent_id ASC
  ";

  let mut stmt = conn
    .prepare(SQL_LOAD_ALL_EDGES)
    .expect("failed to prepare load all edges");
  let mut edges: HashMap<i64, Vec<i64>> = HashMap::new();
  let rows = stmt
    .query_map([], |row| Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?)))
    .expect("failed to query all edges");
  for row in rows {
    let (child, parent) = row.expect("failed to read an edge");
    let parents = edges.entry(child).or_default();
    if parent != ROOT_PARENT {
      parents.push(parent);
    }
  }
  edges
}

pub fn batch_insert(conn: &Connection, rows: &[hierarchy_edges]) {
  const SQL_INSERT_ROOT: &str = "
    INSERT INTO admin_levels_hierarchy (
      admin_level_id,
      parent_id
    )
    SELECT ?1, 0
    WHERE NOT EXISTS (
      SELECT 1
      FROM admin_levels_hierarchy
      WHERE admin_level_id = ?1
    );
  ";

  if rows.is_empty() {
    return;
  }
  let tx = conn
    .unchecked_transaction()
    .expect("failed to begin transaction");
  {
    let mut insert_edge = tx
      .prepare(SQL_INSERT_EDGE)
      .expect("failed to prepare hierarchy edge insert");
    let mut insert_root = tx
      .prepare(SQL_INSERT_ROOT)
      .expect("failed to prepare hierarchy root insert");
    for row in rows {
      if row.parents.is_empty() {
        insert_root
          .execute([row.admin_level_id])
          .expect("failed to insert hierarchy root");
        continue;
      }
      for parent in &row.parents {
        insert_edge
          .execute(rusqlite::params![row.admin_level_id, parent])
          .expect("failed to insert hierarchy edge");
      }
    }
  }
  tx.commit().expect("failed to commit");
}


pub fn replace_parents(conn: &Connection, rows: &[hierarchy_edges]) {
  const SQL_DELETE_EDGES: &str = "
    DELETE FROM admin_levels_hierarchy
    WHERE admin_level_id = ?1
  ";

  if rows.is_empty() {
    return;
  }
  let tx = conn
    .unchecked_transaction()
    .expect("failed to begin transaction");
  {
    let mut delete_edges = tx
      .prepare(SQL_DELETE_EDGES)
      .expect("failed to prepare hierarchy edge delete");
    let mut insert_edge = tx
      .prepare(SQL_INSERT_EDGE)
      .expect("failed to prepare hierarchy edge insert");
    for row in rows {
      delete_edges
        .execute([row.admin_level_id])
        .expect("failed to delete hierarchy edges");
      for parent in &row.parents {
        insert_edge
          .execute(rusqlite::params![row.admin_level_id, parent])
          .expect("failed to insert hierarchy edge");
      }
    }
  }
  tx.commit().expect("failed to commit");
}

