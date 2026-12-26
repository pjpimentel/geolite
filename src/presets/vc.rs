use crate::admin_level::level;

use super::{DEFAULT, extract_osm_admin_levels_preset, index_addresses_preset, preset};

const WORDS_IN_NO_NAME: &str =
  "Saint Vincent VC SVG WI West Indies Corner Cnr Cor And Lot Shop Shops Unit Suite Ste Apt Apartment Floor Block \
   No P O Box Parish Town City Village";

pub const PRESET: preset = preset {
  iso_3166_1_alpha_2: Some("VC"),
  extract_osm_admin_levels: extract_osm_admin_levels_preset {
    admin_levels: &[level::country, level::county, level::street],
    ..DEFAULT.extract_osm_admin_levels
  },
  house_numbers: crate::house_number::house_number_policy {
    drop_values: &[
      "Box 1169",
      "Friendship",
      "Friendship Bay",
      "Grandbay",
      "P.O box 867",
      "Port Elizabeth",
      "Princess Margaret Beach",
      "Retreat",
      "Villa Flat",
    ],
    max_digits: 3,
    meters_per_number: 1.0,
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
      ("hwy.", "highway"),
      ("cres.", "crescent"),
      ("ext.", "extension"),
      ("st.", "saint"),
      ("mt.", "mount"),
      ("sgt.", "sergeant"),
    ],
    level_aliases: &[
      (level::country, "Saint Vincent and the Grenadines", WORDS_IN_NO_NAME),
      (level::county, "Saint George", "Saint George Saint George Kingstown Kingstown Kingstown VC0100 VC0110 VC0120 VC0280 Arnos Vale Calliaqua Villa Belair Sion Hill New Montrose Edinboro Cane Garden Cane Hall Ratho Mill Fountain Dorsetshire Hill Murray's Village Lodge Village Green Hill Richmond Hill Redemption Sharpes Largo Height Ottley Hall Prospect Brighton Diamond Stubbs Calder Argyle Belmont Belvedere Carapan Choppins Ribishi Enhams Fair Hall Glen Akers Gomea Evesham Fenton Victoria Mesopotamia Mespo Marriaqua"),
      (level::county, "Charlotte", "Charlotte Charlotte Charlotte Charlotte Charlotte VC0220 Georgetown Biabou Colonarie Marriaqua Cane End Richland Park Greiggs Lowmans Windward Peruvian Vale New Grounds Adelphi South Rivers North Union Park Hill Byera Mangrove Chester Cottage Dickson Langley Park Orange Hill Sandy Bay Overland London Point Owia Fancy"),
      (level::county, "Saint Andrew", "Saint Andrew Saint Andrew Campden Park Lowmans Bay Lowmans Leeward Clare Valley Questelles Chauncey Vermont Buccament Pembroke Penniston Francois Dubois Rillan Hill"),
      (level::county, "Saint Patrick", "Saint Patrick Saint Patrick Layou Barrouallie Keartons Wallilabou Spring Village Cumberland Coulls Hill Rutland Vale"),
      (level::county, "Saint David", "Saint David Saint David Chateaubelair Chateaubelair Chateaubelair Rose Hall Rosehall Troumaca Fitz Hughes Richmond Vale Petit Bordel Westwood"),
      (level::county, "Grenadines", "Northern Southern Grenadines Bequia VC0400 Port Elizabeth Paget Farm Hamilton Belmont Lower Bay Friendship La Pompe Mustique VC0410 Lovell Dovers Canouan VC0450 Charlestown Mayreau VC0460 Union Island VC0470 VC0472 Clifton Ashton Palm Island Petit Petite Saint Vincent"),
      (level::street, "Fort Charlotte Road", "Road Road Road Road Road Road Road Road Road Road"),
      (level::street, "Front Street", "Belmont Road Port Elizabeth"),
      (level::street, "Hillsboro East", "Hillsboro Street"),
      (level::street, "Nelson Mandela Highway", "Leeward Highway Leeward Highway Pembroke Pembroke Questelles Questelles"),
    ],
    ..DEFAULT.index_addresses
  },
  ..DEFAULT
};
