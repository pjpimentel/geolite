use std::ops::RangeInclusive;

use super::geometry::bounding_box;

const CELLS_PER_DEGREE: f64 = 20.0;
const ROWS: u32 = 3_600;
const COLUMNS: u32 = 7_200;
const CELLS_PER_BLOCK_SIDE: u32 = 10;
const CELLS_PER_BLOCK: u32 = CELLS_PER_BLOCK_SIDE * CELLS_PER_BLOCK_SIDE;
const BLOCKS_PER_ROW: u32 = COLUMNS / CELLS_PER_BLOCK_SIDE;
const LARGE_SIDE_IN_DEGREES: f64 = 1.0;

// ordered by block and, inside one, by the position of the cell in it
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct cell(u32);

impl cell {
  fn at(row: u32, column: u32) -> Self {
    let block = row / CELLS_PER_BLOCK_SIDE * BLOCKS_PER_ROW + column / CELLS_PER_BLOCK_SIDE;
    let position =
      row % CELLS_PER_BLOCK_SIDE * CELLS_PER_BLOCK_SIDE + column % CELLS_PER_BLOCK_SIDE;
    cell(block * CELLS_PER_BLOCK + position)
  }

  pub fn block(self) -> u32 {
    self.0 / CELLS_PER_BLOCK
  }

  pub fn position(self) -> u32 {
    self.0 % CELLS_PER_BLOCK
  }
}

pub fn is_large(bbox: &bounding_box) -> bool {
  bbox.max_lon - bbox.min_lon >= LARGE_SIDE_IN_DEGREES
    || bbox.max_lat - bbox.min_lat >= LARGE_SIDE_IN_DEGREES
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum coverage {
  outside,
  edge,
  inside,
}

pub struct window {
  rows: RangeInclusive<u32>,
  columns: RangeInclusive<u32>,
}

impl window {
  pub fn of(bbox: &bounding_box) -> Self {
    window {
      rows: step_at(bbox.min_lat + 90.0, ROWS)..=step_at(bbox.max_lat + 90.0, ROWS),
      columns: step_at(bbox.min_lon + 180.0, COLUMNS)..=step_at(bbox.max_lon + 180.0, COLUMNS),
    }
  }

  pub fn cells(&self) -> impl Iterator<Item = cell> {
    self
      .rows
      .clone()
      .flat_map(|row| self.columns.clone().map(move |column| cell::at(row, column)))
  }

  pub fn blocks(&self) -> impl Iterator<Item = RangeInclusive<u32>> {
    let columns =
      self.columns.start() / CELLS_PER_BLOCK_SIDE..=self.columns.end() / CELLS_PER_BLOCK_SIDE;
    (self.rows.start() / CELLS_PER_BLOCK_SIDE..=self.rows.end() / CELLS_PER_BLOCK_SIDE)
      .map(move |row| row * BLOCKS_PER_ROW + columns.start()..=row * BLOCKS_PER_ROW + columns.end())
  }

  pub fn coverage_of(&self, block: u32, position: u32) -> coverage {
    let row = block / BLOCKS_PER_ROW * CELLS_PER_BLOCK_SIDE + position / CELLS_PER_BLOCK_SIDE;
    let column = block % BLOCKS_PER_ROW * CELLS_PER_BLOCK_SIDE + position % CELLS_PER_BLOCK_SIDE;
    if !self.rows.contains(&row) || !self.columns.contains(&column) {
      return coverage::outside;
    }
    let is_edge = [*self.rows.start(), *self.rows.end()].contains(&row)
      || [*self.columns.start(), *self.columns.end()].contains(&column);
    if is_edge { coverage::edge } else { coverage::inside }
  }
}

fn step_at(degrees: f64, steps: u32) -> u32 {
  ((degrees * CELLS_PER_DEGREE) as u32).min(steps - 1)
}
