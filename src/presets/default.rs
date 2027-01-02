use crate::admin_level::level;

use super::{
  extract_osm_admin_levels_preset, index_addresses_preset, preset, segments_merge,
  street_suffixes_preset, text_transformation,
};

pub const DEFAULT: preset = preset {
  iso_3166_1_alpha_2: None,
  extract_osm_admin_levels: extract_osm_admin_levels_preset {
    admin_levels: &[level::country, level::region, level::state, level::district, level::county, level::municipality, level::city, level::locality, level::neighborhood, level::street],
    name_priority: &["name"],
  },
  house_numbers: crate::house_number::house_number_policy {
    drop_values: &[],
    max_digits: 5,
    shapes: crate::house_number::policy::SIMPLE_SHAPES,
    allow_hash_prefix: false,
    meters_per_number: 3.0,
  },
  street_kinds: &[],
  street_suffixes: street_suffixes_preset {
    northbound: "northbound",
    eastbound: "eastbound",
    southbound: "southbound",
    westbound: "westbound",
    part: "part",
  },
  merge_admin_levels_segments: segments_merge::name_only,
  index_addresses: index_addresses_preset {
    abbreviations: &[],
    level_aliases: &[],
    spelled_numbers: &[],
    text_transformations: &[text_transformation::lowercase],
    search_compound_numbers: true,
    boosts: crate::admin_level_hierarchy::tantivy_boosts {
      name_exact: 5.0,
      name_fuzzy: 1.5,
      name_phrase: 10.0,
      name_transformed: 2.0,
      hier_exact: 2.0,
      hier_fuzzy: 0.5,
      hier_phrase: 4.0,
      hier_transformed: 0.8,
    },
  },
  suppress_equal_admin_level_names: false,
  geometry_precision: 5,
};
