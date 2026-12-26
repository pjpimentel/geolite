use crate::admin_level::level;

use super::{DEFAULT, extract_osm_admin_levels_preset, index_addresses_preset, preset};

pub const PRESET: preset = preset {
  iso_3166_1_alpha_2: Some("CH"),
  extract_osm_admin_levels: extract_osm_admin_levels_preset {
    admin_levels: &[level::country, level::state, level::city, level::street],
    ..DEFAULT.extract_osm_admin_levels
  },
  house_numbers: DEFAULT.house_numbers,
  street_kinds: &[
    ("avenue", &["av."]),
    ("chemin", &["ch."]),
    ("route", &["rte."]),
    ("place", &["pl."]),
    ("boulevard", &["bd."]),
    ("impasse", &["imp."]),
  ],
  index_addresses: index_addresses_preset {
    abbreviations: &[
      ("str.", "strasse"),
      ("st.", "sankt"),
    ],
    ..DEFAULT.index_addresses
  },
  ..DEFAULT
};
