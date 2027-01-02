pub mod boundaries;

mod default;
mod ag;
mod ar;
mod bb;
mod bo;
mod br;
mod bs;
mod bz;
mod ca;
mod ch;
mod cl;
mod co;
mod cr;
mod cu;
mod dm;
mod r#do;
mod ec;
mod gd;
mod gf;
mod gt;
mod gy;
mod hn;
mod ht;
mod jm;
mod kn;
mod lc;
mod mx;
mod ni;
mod nl;
mod pa;
mod pe;
mod pr;
mod pt;
mod py;
mod sr;
mod sv;
mod tt;
mod us;
mod uy;
mod vc;
mod ve;

pub use default::DEFAULT;

#[derive(Clone, Copy)]
pub struct country {
  pub iso_3166_1_alpha_2: &'static str,
  pub boundary_wkt: &'static str,
}

#[derive(Clone, Copy)]
pub struct preset {
  pub iso_3166_1_alpha_2: Option<&'static str>,
  pub extract_osm_admin_levels: extract_osm_admin_levels_preset,
  pub house_numbers: crate::house_number::house_number_policy,
  // the position of a kind in the list is the id `admin_levels.street_kind` stores: a kind is only
  // ever appended, since a reorder or a removal renames the streets of every base built before it
  pub street_kinds: &'static [(&'static str, &'static [&'static str])],
  pub street_suffixes: street_suffixes_preset,
  pub merge_admin_levels_segments: segments_merge,
  pub index_addresses: index_addresses_preset,
  pub suppress_equal_admin_level_names: bool,
  pub geometry_precision: u8,
}

#[derive(Clone, Copy)]
pub struct extract_osm_admin_levels_preset {
  pub admin_levels: &'static [crate::admin_level::level],
  pub name_priority: &'static [&'static str],
}

#[derive(Clone, Copy)]
pub struct street_suffixes_preset {
  pub northbound: &'static str,
  pub eastbound: &'static str,
  pub southbound: &'static str,
  pub westbound: &'static str,
  pub part: &'static str,
}

#[allow(dead_code)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum segments_merge {
  no_merge,
  name_only,
  kind_and_name,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum text_transformation {
  lowercase,
  fold_accents,
}

#[derive(Clone, Copy)]
pub struct index_addresses_preset {
  pub abbreviations: &'static [(&'static str, &'static str)],
  pub level_aliases: &'static [(crate::admin_level::level, &'static str, &'static str)],
  pub spelled_numbers: &'static [(&'static str, &'static str)],
  pub text_transformations: &'static [text_transformation],
  pub search_compound_numbers: bool,
  pub boosts: crate::admin_level_hierarchy::tantivy_boosts,
}

pub const COUNTRY_PRESETS: &[&preset] = &[
  &ag::PRESET,
  &ar::PRESET,
  &bb::PRESET,
  &bo::PRESET,
  &br::PRESET,
  &bs::PRESET,
  &bz::PRESET,
  &ca::PRESET,
  &ch::PRESET,
  &cl::PRESET,
  &co::PRESET,
  &cr::PRESET,
  &cu::PRESET,
  &dm::PRESET,
  &r#do::PRESET,
  &ec::PRESET,
  &gd::PRESET,
  &gf::PRESET,
  &gt::PRESET,
  &gy::PRESET,
  &hn::PRESET,
  &ht::PRESET,
  &jm::PRESET,
  &kn::PRESET,
  &lc::PRESET,
  &mx::PRESET,
  &ni::PRESET,
  &nl::PRESET,
  &pa::PRESET,
  &pe::PRESET,
  &pr::PRESET,
  &pt::PRESET,
  &py::PRESET,
  &sr::PRESET,
  &sv::PRESET,
  &tt::PRESET,
  &us::PRESET,
  &uy::PRESET,
  &vc::PRESET,
  &ve::PRESET,
];

const _: () = {
  assert!(DEFAULT.geometry_precision <= crate::admin_level::twkb::OSM_PRECISION);
  let mut at = 0;
  while at < COUNTRY_PRESETS.len() {
    assert!(COUNTRY_PRESETS[at].geometry_precision <= crate::admin_level::twkb::OSM_PRECISION);
    at += 1;
  }
};

pub fn for_country(iso: Option<&str>) -> preset {
  let Some(iso) = iso else {
    return DEFAULT;
  };
  COUNTRY_PRESETS
    .iter()
    .find(|p| p.iso_3166_1_alpha_2.is_some_and(|code| code.eq_ignore_ascii_case(iso)))
    .map_or(DEFAULT, |p| **p)
}

pub fn iso_key(iso: &str) -> Option<&'static str> {
  boundaries::ALL
    .iter()
    .map(|c| c.iso_3166_1_alpha_2)
    .find(|code| code.eq_ignore_ascii_case(iso))
}

pub fn street_suffixes() -> impl Iterator<Item = street_suffixes_preset> {
  std::iter::once(&DEFAULT)
    .chain(COUNTRY_PRESETS.iter().copied())
    .map(|preset| preset.street_suffixes)
}

pub fn name_tags() -> Vec<&'static str> {
  let mut tags: Vec<&'static str> = Vec::new();
  for preset in std::iter::once(&DEFAULT).chain(COUNTRY_PRESETS.iter().copied()) {
    for &tag in preset.extract_osm_admin_levels.name_priority {
      if !tags.contains(&tag) {
        tags.push(tag);
      }
    }
  }
  tags
}
