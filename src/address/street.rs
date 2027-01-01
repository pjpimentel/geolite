use std::collections::HashMap;

use geo::{Geometry, MultiLineString};
use rusqlite::Connection;

use super::entity::match_sources;
use crate::admin_level::geometry::lines_of;
use crate::admin_level::repository::{self as admin_level_repository, street_row};

pub(super) struct divided_streets {
  pub(super) rows: HashMap<i64, Vec<street_row>>,
  geometries: HashMap<i64, Geometry<f64>>,
}

impl divided_streets {
  pub(super) fn of(conn: &Connection, ids: &[i64]) -> Self {
    let mut street_ids: Vec<i64> =
      admin_level_repository::street_ids_by_row(conn, ids).into_values().collect();
    street_ids.sort_unstable();
    street_ids.dedup();
    let mut rows: HashMap<i64, Vec<street_row>> = HashMap::new();
    for row in admin_level_repository::rows_of_streets(conn, &street_ids) {
      rows.entry(row.street_id).or_default().push(row);
    }
    let geometries = rows
      .iter()
      .map(|(&street_id, rows)| {
        let lines = rows
          .iter()
          .flat_map(|row| lines_of(row.wkb.geometry().clone()))
          .collect();
        (street_id, Geometry::MultiLineString(MultiLineString(lines)))
      })
      .collect();
    divided_streets {
      rows,
      geometries,
    }
  }

  pub(super) fn row_ids(&self) -> impl Iterator<Item = i64> {
    self.rows.values().flatten().map(|row| row.id)
  }

  pub(super) fn rows_beside(&self, id: i64, sources: &match_sources) -> Vec<i64> {
    sources
      .street_id_of(id)
      .and_then(|street_id| self.rows.get(&street_id))
      .map_or_else(|| vec![id], |rows| rows.iter().map(|row| row.id).collect())
  }

  pub(super) fn geometry_of(&self, id: i64, sources: &match_sources) -> Option<&Geometry<f64>> {
    sources.street_id_of(id).and_then(|street_id| self.geometries.get(&street_id))
  }

  pub(super) fn geometries(&self) -> impl Iterator<Item = (i64, &Geometry<f64>)> {
    self.geometries.iter().map(|(&street_id, geometry)| (street_id, geometry))
  }
}
