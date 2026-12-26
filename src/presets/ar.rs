use crate::admin_level::level;

use super::{DEFAULT, extract_osm_admin_levels_preset, index_addresses_preset, preset};

pub const PRESET: preset = preset {
  iso_3166_1_alpha_2: Some("AR"),
  extract_osm_admin_levels: extract_osm_admin_levels_preset {
    name_priority: &["name:es", "name"],
    admin_levels: &[level::country, level::state, level::district, level::city, level::neighborhood, level::street],
  },
  house_numbers: crate::house_number::house_number_policy {
    drop_values: &["s/n", "sn", "s/nº", "s/no", "s/n.", "s n"],
    ..DEFAULT.house_numbers
  },
  street_kinds: &[
    ("avenida", &["av.", "avda."]),
    ("pasaje", &["pje.", "psje."]),
    ("diagonal", &["diag."]),
    ("boulevard", &["bv.", "blvd.", "bvard.", "bvd."]),
    ("bulevar", &["bv.", "blvd.", "bvard.", "bvd.", "bvar."]),
    ("camino", &["cno."]),
    ("ruta", &["rta."]),
    ("autopista", &["autop."]),
  ],
  index_addresses: index_addresses_preset {
    abbreviations: &[
      ("almte.", "almirante"),
      ("alte.", "almirante"),
      ("arq.", "arquitecto"),
      ("as.", "aires"),
      ("brig.", "brigadier"),
      ("bs.", "buenos"),
      ("bulevar", "boulevard"),
      ("cap.", "capitán"),
      ("cjal.", "concejal"),
      ("cmte.", "comandante"),
      ("cnel.", "coronel"),
      ("cnl.", "coronel"),
      ("cte.", "comandante"),
      ("dr.", "doctor"),
      ("dra.", "doctora"),
      ("gdor.", "gobernador"),
      ("gob.", "gobernador"),
      ("gral.", "general"),
      ("grl.", "general"),
      ("ing.", "ingeniero"),
      ("int.", "intendente"),
      ("mons.", "monseñor"),
      ("ntra.", "nuestra"),
      ("pbro.", "presbítero"),
      ("pdte.", "presidente"),
      ("pres.", "presidente"),
      ("prof.", "profesor"),
      ("pte.", "presidente"),
      ("sgto.", "sargento"),
      ("sra.", "señora"),
      ("sta.", "santa"),
      ("sto.", "santo"),
      ("tte.", "teniente"),
    ],
    ..DEFAULT.index_addresses
  },
  ..DEFAULT
};
