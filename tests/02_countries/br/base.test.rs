use crate::common::harness::world;
use crate::quality::country_of;

pub(crate) fn world() -> &'static world {
  country_of("br").world()
}
