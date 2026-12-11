use crate::admin_level::level;

use super::{DEFAULT, extract_osm_admin_levels_preset, index_addresses_preset, preset};

pub const PRESET: preset = preset {
  iso_3166_1_alpha_2: Some("BR"),
  extract_osm_admin_levels: extract_osm_admin_levels_preset {
    name_priority: &["name:pt", "name"],
    admin_levels: &[level::country, level::state, level::city, level::neighborhood, level::street],
  },
  house_numbers: crate::house_number::house_number_policy {
    drop_values: &["s/n", "sn", "s/nº", "s/no", "s/n.", "s n"],
    meters_per_number: 1.0,
    ..DEFAULT.house_numbers
  },
  index_addresses: index_addresses_preset {
    abbreviations: &[
      ("r.", "rua"),
      ("av.", "avenida"),
      ("pç.", "praça"),
      ("pca.", "praça"),
      ("trav.", "travessa"),
      ("estr.", "estrada"),
      ("rod.", "rodovia"),
      ("al.", "alameda"),
    ],
    spelled_numbers: &[
      ("1", "um"),
      ("2", "dois"),
      ("3", "três"),
      ("4", "quatro"),
      ("5", "cinco"),
      ("6", "seis"),
      ("7", "sete"),
      ("8", "oito"),
      ("9", "nove"),
      ("10", "dez"),
      ("11", "onze"),
      ("12", "doze"),
      ("13", "treze"),
      ("14", "catorze"),
      ("15", "quinze"),
      ("16", "dezesseis"),
      ("17", "dezessete"),
      ("18", "dezoito"),
      ("19", "dezenove"),
      ("20", "vinte"),
      ("21", "vinte e um"),
      ("22", "vinte e dois"),
      ("23", "vinte e três"),
      ("24", "vinte e quatro"),
      ("25", "vinte e cinco"),
      ("26", "vinte e seis"),
      ("27", "vinte e sete"),
      ("28", "vinte e oito"),
      ("29", "vinte e nove"),
      ("30", "trinta"),
      ("31", "trinta e um"),
    ],
    ..DEFAULT.index_addresses
  },
};
