use crate::admin_level::level;

use super::{DEFAULT, extract_osm_admin_levels_preset, index_addresses_preset, preset};

const WORDS_IN_NO_NAME: &str =
  "Saint Lucia St Lucia LC WI West Indies Corner Cnr Cor And Lot Shop Shops Unit Suite Ste Apt Apartment Floor Block \
   No P O Box Quarter District Town City Village";

pub const PRESET: preset = preset {
  iso_3166_1_alpha_2: Some("LC"),
  extract_osm_admin_levels: extract_osm_admin_levels_preset {
    admin_levels: &[level::country, level::state, level::neighborhood, level::street],
    ..DEFAULT.extract_osm_admin_levels
  },
  house_numbers: crate::house_number::house_number_policy {
    drop_values: &[
      "Waterfront",
      "Trou Garnier",
      "Chakiro Court",
      "La Clery P. O.",
      "PO Box 251",
      "booth # 2",
    ],
    max_digits: 2,
    ..DEFAULT.house_numbers
  },
  index_addresses: index_addresses_preset {
    abbreviations: &[
      ("st.", "street"),
      ("str.", "street"),
      ("rd.", "road"),
      ("ave.", "avenue"),
      ("av.", "avenue"),
      ("dr.", "drive"),
      ("ln.", "lane"),
      ("blvd.", "boulevard"),
      ("hwy.", "highway"),
      ("cres.", "crescent"),
      ("cl.", "close"),
      ("pl.", "place"),
      ("ter.", "terrace"),
      ("cir.", "circle"),
      ("sq.", "square"),
      ("hts.", "heights"),
      ("gdns.", "gardens"),
      ("ext.", "extension"),
      ("st.", "saint"),
      ("mt.", "mount"),
      ("wm.", "william"),
      ("n.", "north"),
      ("s.", "south"),
      ("e.", "east"),
      ("w.", "west"),
    ],
    level_aliases: &[
      (level::country, "Saint Lucia", WORDS_IN_NO_NAME),
      (level::state, "Castries", "Castries Castries Castries Castries Castries LC02 LC04 LC05 LC06 Vigie La Clery Morne Fortune Conway Pointe Seraphine Marigot Bexon Babonneau"),
      (level::state, "Gros Islet", "Gros Islet Gros Islet Gros Islet Gros Islet Gros Islet LC01 Gros Ilet Rodney Bay Reduit Massade Bonne Terre Cap Estate Union Bois d'Orange"),
      (level::state, "Anse La Raye", "Anse La Raye Anse La Raye Anse La Raye Anse La Raye Anse La Raye LC08 Massacre Au Tabor"),
      (level::state, "Canaries", "Canaries Canaries Canaries Canaries Canaries"),
      (level::state, "Soufrière", "Soufrière Soufrière Soufrière Soufrière Soufrière LC09 New Development"),
      (level::state, "Choiseul", "Choiseul Choiseul Choiseul Choiseul Choiseul LC10 La Fargue"),
      (level::state, "Laborie", "Laborie Laborie Laborie Laborie Laborie LC11 Piaye"),
      (level::state, "Vieux Fort", "Vieux Fort Vieux Fort Vieux Fort Vieux Fort Vieux Fort LC12 Black Bay Augier"),
      (level::state, "Micoud", "Micoud Micoud Micoud Micoud Micoud LC14 LC15 Mon Repos"),
      (level::state, "Dennery", "Dennery Dennery Dennery Dennery Dennery LC16 LC17 Richfond"),
      (level::street, "John Compton Highway", "Waterfront Castries Waterfront"),
      (level::street, "Chaussée Road", "Chausee Road"),
      (level::street, "Sir Julian R. Hunte Highway", "Castries Gros Islet Highway"),
      (level::street, "Saint Jude's Highway", "Judes Highway"),
      (level::street, "West Quinian Street", "Quinlan Street"),
    ],
    ..DEFAULT.index_addresses
  },
  ..DEFAULT
};
