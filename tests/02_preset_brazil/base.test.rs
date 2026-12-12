use crate::common::harness::{scenario, world, world_cell};
use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

struct base {
  scenario: scenario,
  world: world_cell,
}

// one cell per pbf for the whole binary: two cells of the same pbf would build the same folder at
// the same time.
static BASES: Mutex<BTreeMap<String, &'static base>> = Mutex::new(BTreeMap::new());

pub(crate) fn world_of(pbf: &str) -> &'static world {
  let base: &'static base = BASES
    .lock()
    .unwrap_or_else(PoisonError::into_inner)
    .entry(pbf.to_string())
    .or_insert_with(|| {
      Box::leak(Box::new(base {
        scenario: scenario {
          region: "02_preset_brazil",
          fixture_dir: "02_preset_brazil",
          pbf: pbf.to_string().leak(),
        },
        world: world_cell::new(),
      }))
    });
  base.world.get(&base.scenario)
}

pub(crate) fn world() -> &'static world {
  world_of("brazil.osm.pbf")
}
