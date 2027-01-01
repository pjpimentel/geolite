use crate::admin_level::level;

use super::{DEFAULT, extract_osm_admin_levels_preset, index_addresses_preset, preset};

pub const PRESET: preset = preset {
  iso_3166_1_alpha_2: Some("CO"),
  extract_osm_admin_levels: extract_osm_admin_levels_preset {
    name_priority: &["name:es", "name"],
    admin_levels: &[level::country, level::state, level::county, level::city, level::street],
  },
  house_numbers: crate::house_number::house_number_policy {
    drop_values: &["s/n", "sn", "s/nº", "s/no", "s/n.", "s n"],
    shapes: crate::house_number::policy::COMPOUND_SHAPES,
    allow_hash_prefix: true,
    ..DEFAULT.house_numbers
  },
  street_kinds: &[
    ("carrera", &["cra.", "kra.", "kr.", "cr."]),
    ("calle", &["cl.", "cll."]),
    ("avenida", &["av.", "avda."]),
    ("diagonal", &["dg.", "diag."]),
    ("transversal", &["tv.", "trv.", "trans.", "transv."]),
    ("urbanización", &["urb."]),
  ],
  index_addresses: index_addresses_preset {
    abbreviations: &[
      ("gral.", "general"),
      ("pdte.", "presidente"),
      ("dr.", "doctor"),
      ("sta.", "santa"),
      ("sto.", "santo"),
      ("ac.", "calle"),
      ("ak.", "carrera"),
      ("oe.", "oeste"),
    ],
    level_aliases: &[(level::state, "Bogotá, Distrito Capital", "DC")],
    search_compound_numbers: false,
    ..DEFAULT.index_addresses
  },
  ..DEFAULT
};
