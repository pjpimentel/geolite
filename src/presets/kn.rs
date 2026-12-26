use crate::admin_level::level;

use super::{DEFAULT, extract_osm_admin_levels_preset, index_addresses_preset, preset};

const WORDS_IN_NO_NAME: &str =
  "Federation KN WI West Indies Corner Cnr Cor Of And Lot Shop Shops Unit Suite Ste Apt Apartment Floor Block \
   Building Bldg No P O Box Parish Town City Village";

pub const PRESET: preset = preset {
  iso_3166_1_alpha_2: Some("KN"),
  extract_osm_admin_levels: extract_osm_admin_levels_preset {
    admin_levels: &[level::country, level::state, level::county, level::neighborhood, level::street],
    ..DEFAULT.extract_osm_admin_levels
  },
  house_numbers: crate::house_number::house_number_policy {
    drop_values: &[
      "869",
      "6633338",
      "6633811",
      "Building #29",
      "Koi Building",
      "Clay Ghaut",
      "Clay Ghaut Estate",
      "Holme's Hill",
      "Market Shop",
      "Zetlands Village",
      "Zion",
    ],
    max_digits: 3,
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
      ("pl.", "place"),
      ("ter.", "terrace"),
      ("cir.", "circle"),
      ("sq.", "square"),
      ("hts.", "heights"),
      ("gdns.", "gardens"),
      ("ext.", "extension"),
      ("st.", "saint"),
      ("dr.", "doctor"),
      ("mt.", "mount"),
      ("n.", "north"),
      ("s.", "south"),
      ("e.", "east"),
      ("w.", "west"),
    ],
    level_aliases: &[
      (level::country, "Saint Kitts and Nevis", WORDS_IN_NO_NAME),
      (level::state, "Saint Kitts", "Christopher KN WI West Indies"),
      (level::state, "Nevis", "KN WI West Indies"),
      (level::county, "Saint George Basseterre", "Frigate Bird Rock Port Zante Irish Newtown Fortlands Buckley's Buckleys Shadwell LaGuerite Brumaire Greenlands"),
      (level::county, "Saint Peter Basseterre", "Peter's Peters Monkey Hill Conaree Canada Ogees Bayford's Bayfords Stapleton La Monge Kittian Village Half Moon"),
      (level::county, "Saint Mary Cayon", "Lodge Ottley's Ottleys Keys"),
      (level::county, "Christ Church Nichola Town", "Molineux Mansion Phillips Bourryeau"),
      (level::county, "Saint John Capisterre", "Saddlers Dieppe Tabernacle Parson's Parsons Ground Belle Vue"),
      (level::county, "Saint Paul Capisterre", "Paul's Pauls Newton Ground"),
      (level::county, "Saint Anne Sandy Point", "Sandy Point Town Fig Tree"),
      (level::county, "Saint Thomas Middle Island", "Old Road Town Half Way Tree New Guinea Brimstone Hill Verchilds"),
      (level::county, "Trinity Palmetto Point", "Boyds Boyd's Challengers"),
      (level::county, "Saint Thomas Lowland", "Cotton Ground Craddocks Barnes Ghaut Fern Hill Jessups Pinney's Pinneys"),
      (level::county, "Saint James Windward", "Newcastle New Castle Camps Butlers Brick Kiln Rawlins Burnaby Mannings Hick's Hicks New River Oualie"),
      (level::county, "Saint John Figtree", "John's Johns Fig Tree Bath Brown Hill Pasture Ground Prospect Cane Garden Church"),
      (level::county, "Saint George Gingerland", "Zion Market Shop Stoney Hill"),
      (level::street, "St. Johnston Avenue", "Johnston Johnston Johnston Johnston Johnston Johnston Johnston Johnston Johnston Johnston"),
      (level::street, "St Johnston Avenue", "Johnston Johnston Johnston Johnston Johnston Johnston Johnston Johnston Johnston Johnston"),
      (level::street, "St. James Drag Raceway", "Raceway Raceway Raceway Raceway Raceway Raceway Raceway Raceway Raceway Raceway"),
      (level::street, "Saint James Drag Raceway", "Raceway Raceway Raceway Raceway Raceway Raceway Raceway Raceway Raceway Raceway"),
      (level::street, "Saint George Boulevard", "Boulevard Boulevard Boulevard Boulevard Boulevard Boulevard Boulevard Boulevard Boulevard Boulevard"),
      (level::street, "Saint Peter Street", "Peter Peter Peter Peter Peter Peter Peter Peter Peter Peter"),
      (level::street, "Nevis Peak Trail", "Trail Trail Trail Trail Trail Trail Trail Trail Trail Trail"),
      (level::street, "Saint Kitts Eco-Park Access Road", "Access Access Access Access Access Access Access Access Access Access"),
      (level::street, "Nevis Street", "Newtown Newtown Newtown"),
      (level::street, "Wigley Ave", "Wigley Avenue"),
      (level::street, "Uhral Saint Clair Swanston Highway", "Island Main Road Swanston Highway"),
      (level::street, "Island Main Road", "Old Road Island Main Road"),
      (level::street, "Taylors Road", "Taylor's Taylors Range"),
      (level::street, "Horsfords Road", "Horsford Hosford Road"),
      (level::street, "Rawlin's Road", "Rawlins Road"),
      (level::street, "Hanley's Road", "Hanleys Hanley Road"),
    ],
    ..DEFAULT.index_addresses
  },
  ..DEFAULT
};
