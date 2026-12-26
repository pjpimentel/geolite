use crate::admin_level::level;

use super::{DEFAULT, extract_osm_admin_levels_preset, index_addresses_preset, preset};

const WORDS_IN_NO_NAME: &str =
  "GD WI W I West Indies Corner Cnr Cor And Lot Shop Shops Unit Suite Ste Apt Apartment Floor Block \
   Building Bldg No P O Box Off Parish Town City Village";

pub const PRESET: preset = preset {
  iso_3166_1_alpha_2: Some("GD"),
  extract_osm_admin_levels: extract_osm_admin_levels_preset {
    admin_levels: &[level::country, level::county, level::street],
    ..DEFAULT.extract_osm_admin_levels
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
      ("ct.", "court"),
      ("pl.", "place"),
      ("ter.", "terrace"),
      ("terr.", "terrace"),
      ("cir.", "circle"),
      ("hts.", "heights"),
      ("gdns.", "gardens"),
      ("ext.", "extension"),
      ("st.", "saint"),
      ("mt.", "mount"),
      ("dr.", "doctor"),
      ("n.", "north"),
      ("s.", "south"),
      ("e.", "east"),
      ("w.", "west"),
    ],
    level_aliases: &[
      (level::country, "Grenada", WORDS_IN_NO_NAME),
      (level::county, "Saint George", "St. George's Georges Saint George Saint George Saint George St. George's Belmont Calivigny Grand Anse Morne Rouge Lance Aux Epines Springs Marian Morne Jaloux Fort Jeudy Marlborough New Westerhall Hope Vale La Borie St. George's University Campus Mount Gay Tempe Grand Mal Mount Moritz Brizan Happy Hill Moliniere Grand Anse Housing Scheme Beausejour Mount Parnassus Woburn True Blue Egmont Mardigras Cherry Hill River Road Darbeau Annandale Willis La Mode Boca Beaulieu Mount Hartman Saint Paul's Calliste Frequente Mont Toute Vendome Fontenoy Mallfoot Grenville Vale Confer Lyda Fenton Village Karland Park"),
      (level::county, "Carriacou and Petite Martinique", "Petit Carriacou and Petite Martinique Carriacou and Petite Martinique Carriacou and Petite Martinique Top Hill Grand Bay Hillsborough Windward Bogles Dover L'Esterre Belmont Hermitage Mount Pleasant Six Roads Argyle"),
      (level::county, "Saint Andrew", "St. Andrew's Andrews Saint Andrew Saint Andrew Saint Andrew Grenville Marquis Tivoli Crochu Mount Carmel Soubise Telescope Harford La Poterie Simon Grand Bras Clabony Pearls Nianganfoix Birchgrove Paradise Conference Moya Paraclete Mount Horne La Filette Saab Dunfermline"),
      (level::county, "Saint Patrick", "St. Patrick's Patricks Saint Patrick Saint Patrick Saint Patrick Sauteurs Hermitage Morne Fendue Mount Rich River Sallee Union Snell Hall Mount Craven Mount Rodney Mount Alexander Samaritan La Taste Mount Rose Chantimelle Levera Bathway La Fortune Rose Hill Marli Saint Patrick"),
      (level::county, "Saint Mark", "St. Mark's Marks Saint Mark Saint Mark Saint Mark Victoria Industry Duquesne Waltham Non Pariel"),
      (level::county, "Saint John", "St. John's Johns Saint John Saint John Saint John Gouyave Grand Roy Clozier Florida Saint Mary Marigot Loretto Maran Concord Mount Granby Belvidere Dougaldston Mount Nesbit Black Bay"),
      (level::county, "Saint David", "St. David's Davids Saint David Saint David Saint David Westerhall Point Red Gate Westerhall Pomme Rose Providence Corinth La Sagesse Bellevue Perdmontemps Old Westerhall Marlmount Laura Morne Gazo Westerhall Heights Batocasse La Tante Coal's Gap Petite Esperance"),
      (level::street, "Herbert Blaize Street", "H A Blaize Street"),
      (level::street, "True Blue Drive", "True Blue Road"),
      (level::street, "Petite Martinique Road", "Main Street"),
      (level::street, "Patterson Street", "Paterson Street"),
      (level::street, "Seaton Brown Street", "Seaton Browne Street"),
      (level::street, "Queen Street", "Queen's Queens Street"),
      (level::street, "Eastern Road", "Eastern Main Road"),
      (level::street, "Western Road", "Western Main Road"),
      (level::street, "Grand Anse Road", "Grand Anse Main Road"),
      (level::street, "Kirani James Boulevard", "Lagoon Road"),
      (level::street, "Point Drive", "Point Drive Point Drive Point Drive Lance L Anse Aux Epines Main Road Stretch"),
      (level::street, "Saint George - Grenville Road", "Grenville Road Road Road Road Road Road Road Road"),
      (level::street, "Saint David Street", "Street Street Street Street Street Street Street Street Street Street"),
      (level::street, "Saint Patrick Road", "Road Road Road Road Road Road Road Road Road Road"),
      (level::street, "Saint John Street", "Street Street Street Street Street Street Street Street Street Street"),
      (level::street, "Saint John's Street", "Street Street Street Street Street Street Street Street Street Street"),
      (level::street, "Saint David's Cemetery Road", "Cemetery Road Cemetery Road Cemetery Road Cemetery Road Cemetery Road Cemetery Road Cemetery Road Cemetery Road Cemetery Road Cemetery Road"),
      (level::street, "George Patterson Street", "Patterson Street Patterson Street Patterson Street Patterson Street Patterson Street Patterson Street Patterson Street Patterson Street Patterson Street Patterson Street"),
      (level::street, "Saint John Road", "Road Road Road Road Road Road Road Road Road Road"),
      (level::street, "King George V Street", "Street Street Street Street Street Street Street Street Street Street"),
      (level::street, "Saint Peter's Street", "Street Street Street Street Street Street Street Street Street Street"),
      (level::street, "Saint Juille Street", "Street Street Street Street Street Street Street Street Street Street"),
      (level::street, "Wharf Road", "Wharf Road Carenage"),
    ],
    ..DEFAULT.index_addresses
  },
  ..DEFAULT
};
