use std::path::Path;

use geo::{Geometry, Point};

const PRECISION: u8 = 5;

pub struct synthetic<'a> {
  pub node_id: u64,
  pub admin_level_id: i64,
  pub number: &'a str,
  pub point: Point<f64>,
}

pub fn append(sqlite: &Path, numbers: &[synthetic]) {
  const SQL_INSERT: &str = "
    INSERT INTO house_numbers (
      node_id,
      admin_level_id,
      number,
      wkb,
      strategy
    ) VALUES (
      ?1,
      ?2,
      ?3,
      ?4,
      0
    )
  ";

  let conn = rusqlite::Connection::open(sqlite).expect("failed to open the base for writing");
  for number in numbers {
    let wkb = super::twkb::encode(&Geometry::Point(number.point), PRECISION);
    conn
      .execute(
        SQL_INSERT,
        rusqlite::params![
          number.node_id as i64,
          number.admin_level_id,
          number.number,
          wkb
        ],
      )
      .expect("failed to insert a synthetic house number");
  }
}
