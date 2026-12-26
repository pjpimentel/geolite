use crate::admin_level::level;

use super::{DEFAULT, extract_osm_admin_levels_preset, index_addresses_preset, preset};

const WORDS_IN_NO_NAME: &str =
  "Dominica Dominica Dominica Dominica Dominica Commonwealth Of DM WI West Indies Corner Cnr Cor \
   And Lot Shop Shops Unit Suite Ste Apt Apartment Floor Block No P O Box Parish District Town City Village";

pub const PRESET: preset = preset {
  iso_3166_1_alpha_2: Some("DM"),
  extract_osm_admin_levels: extract_osm_admin_levels_preset {
    admin_levels: &[level::country, level::state, level::county, level::neighborhood, level::street],
    ..DEFAULT.extract_osm_admin_levels
  },
  house_numbers: crate::house_number::house_number_policy {
    drop_values: &["JUPA 2", "00 Sea Side"],
    max_digits: 3,
    meters_per_number: 6.0,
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
      ("st.", "saint"),
      ("dr.", "doctor"),
      ("pres.", "president"),
      ("mt.", "mount"),
    ],
    level_aliases: &[
      (level::country, "Dominica", WORDS_IN_NO_NAME),
      (level::state, "Saint Andrew Parish", "Saint Andrew Saint Andrew Marigot Wesley Calibishie Woodford Hill Vieille Case Penville Pennville Thibaud Bense Hampstead Anse du Mé Paix Bouche Dos D'Ane Concord La Source"),
      (level::state, "Saint David Parish", "Saint David Saint David Castle Bruce Rosalie Grand Fond Petite Soufriere Riviere Cyrique Ciriques Morne Jaune Good Hope Saint Sauveur Salybia Sineku Bataka Atkinson Kalinago Territory"),
      (level::state, "Saint George Parish", "Saint George Saint George Castle Comfort Newtown Loubiere Wallhouse Trafalgar Laudat Wotten Waven Giraudel Eggleston Morne Prosper Copt Hall Fond Cani Bellevue Chopin"),
      (level::state, "Saint John Parish", "Saint John Saint John Portsmouth Picard Glanvillia Lagoon Zicack Tanetane Toucari Capuchin Clifton Cottage Cocoyer Borne Savanne Paille Morne a Louis"),
      (level::state, "Saint Joseph Parish", "Saint Joseph Saint Joseph Salisbury Layou Mero Coulibistrie Belles Morne Rachette"),
      (level::state, "Saint Luke Parish", "Saint Luke Saint Luke Pointe Michel"),
      (level::state, "Saint Mark Parish", "Saint Mark Saint Mark Soufriere Scotts Scott's Head Galion"),
      (level::state, "Saint Patrick Parish", "Saint Patrick Saint Patrick Grand Bay Grandbay Berekua La Plaine Delices Boetica Bagatelle Dubuc Fond St Jean Petite Savanne Pichelin Plaisance Stowe Tête Morne"),
      (level::state, "Saint Paul Parish", "Saint Paul Saint Paul Canefield Mahaut Massacre Campbell Check Hall Cochrane Jimmit River Estate Morne Daniel Pont Cassé Tarreau Warner"),
      (level::state, "Saint Peter Parish", "Saint Peter Saint Peter Colihaut Dublanc Bioche"),
      (level::county, "Roseau", "Roseau Roseau Roseau Roseau Roseau Goodwill Pottersville Potters Ville Bath Estate Stockfarm Stock Farm Fond Cole Colé Elm's Elms Hall Tarish Pit Yampiece Saint Aroment Aromant Silver Lake Louisville"),
      (level::neighborhood, "Portsmouth Central", "Portsmouth Portsmouth Portsmouth"),
      (level::neighborhood, "Glanvillia", "Glanvillia Portsmouth"),
      (level::neighborhood, "Picard", "Picard Portsmouth"),
      (level::street, "St. Aromant", "Aromant Aromant Aromant Aromant Aromant Aromant Aromant Aromant Aromant Aromant"),
      (level::street, "Roseau Valley Road", "Valley Valley Valley Valley Valley Valley Valley Valley Valley Valley"),
      (level::street, "Roseau River Bridge", "Bridge Bridge Bridge Bridge Bridge Bridge Bridge Bridge Bridge Bridge"),
      (level::street, "Dominica/China Friendship Bridge", "Bridge Bridge Bridge Bridge Bridge Bridge Bridge Bridge Bridge Bridge"),
      (level::street, "Edward Olivier Leblanc Highway", "Oliver E O West Coast"),
      (level::street, "Great Malborough Street", "Marlborough"),
      (level::street, "Elmshall Road", "Elms Elm's Hall"),
      (level::street, "Grand Bay Road", "Main"),
      (level::street, "Dame Mary Eugenia Charles Boulevard", "Bayfront Bay Front"),
      (level::street, "Wotton Waven Road", "Wotten"),
      (level::street, "Hodges Lane", "Hodge's"),
    ],
    spelled_numbers: &[
      ("1st", "first"),
      ("2nd", "second"),
      ("3rd", "third"),
      ("4th", "fourth"),
      ("5th", "fifth"),
      ("8th", "eighth"),
      ("9th", "ninth"),
      ("10th", "tenth"),
      ("12th", "twelfth"),
      ("13th", "thirteenth"),
      ("15th", "fifteenth"),
    ],
    ..DEFAULT.index_addresses
  },
  ..DEFAULT
};
