use crate::admin_level::level;

use super::{DEFAULT, extract_osm_admin_levels_preset, index_addresses_preset, preset};

const WORDS_IN_NO_NAME: &str =
  "Antigua Antigua Barbuda AG ANU WI W I West Indies Corner Cnr Cor And Lot Shop Shops Unit Suite Ste Apt Apartment \
   Floor Block No P O Box Parish Town City Village";

pub const PRESET: preset = preset {
  iso_3166_1_alpha_2: Some("AG"),
  extract_osm_admin_levels: extract_osm_admin_levels_preset {
    admin_levels: &[level::country, level::county, level::neighborhood, level::street],
    ..DEFAULT.extract_osm_admin_levels
  },
  house_numbers: crate::house_number::house_number_policy {
    drop_values: &[
      "POB 1448",
      "P.O. Box 736",
      "Heritage Quay",
      "Commercial Centre",
      "Victoria Park",
      "Gunpowder House",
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
      ("cl.", "close"),
      ("ct.", "court"),
      ("pl.", "place"),
      ("cir.", "circle"),
      ("sq.", "square"),
      ("hts.", "heights"),
      ("gdns.", "gardens"),
      ("est.", "estate"),
      ("ext.", "extension"),
      ("st.", "saint"),
      ("mt.", "mount"),
      ("dr.", "doctor"),
      ("n.", "north"),
      ("s.", "south"),
      ("e.", "east"),
      ("w.", "west"),
      ("sydney", "sidney"),
      ("independance", "independence"),
    ],
    level_aliases: &[
      (level::country, "Antigua and Barbuda", WORDS_IN_NO_NAME),
      (level::county, "Saint John", "Saint John Saint John St. John's St. Johns St. John's St. Johns St. John's St. Johns Barnes Hill Prison Farm Bathlodge Bellevue Heights Belmont Bendals Blue Waters Branns Hamlet Buckleys Buckley's Cedar Grove Clare Hall Clarkes Hill Cooks Hill Creekside Crosbies Dickenson Bay Emanuel Five Islands Friars Hill Golden Grove Grays Farm Green Bay Hatton Herberts Hodges Bay Jacks Hill Marble Hill McKinnon's McKinnons Paradise View Potters Renfrew Runaway Bay Scotts Hill Skerretts Skerritts Pasture St. Claire Tomlinson Trade Winds Villa Yeptons Yorks All Saints"),
      (level::county, "Saint George", "Saint George Saint George St. George's St. Georges Osbourn Piggotts Barnes Hill Blackman's Carlisle Coolidge Fitches Creek Gunthorpes Lightfoot New Winthorpes Sea View Farm Long Island North Sound"),
      (level::county, "Saint Peter", "Saint Peter Saint Peter St. Peter's St. Peters Parham Pares Vernons Crabbs Diamonds Freemans Mount Joy"),
      (level::county, "Saint Philip", "Saint Philip Saint Philip St. Philip's St. Philips Freetown Free Town Glanvilles Long Bay Long Lane Collins Mill Reef Half Moon Bay Montpelier Newfield Seatons Willikies"),
      (level::county, "Saint Paul", "Saint Paul Saint Paul St. Paul's St. Pauls English Harbour Falmouth Falmouth Harbour Liberta Bethesda Christian Hill Cobbs Cross Dieppe Bay Dow Hill Green Hill Marsh Village Pattersons Piccadilly Swetes Table Hill Tyrells All Saints Shirley Heights Nelson's Dockyard"),
      (level::county, "Saint Mary", "St. Mary's St. Marys Bolans Jennings Jolly Harbour Old Road Urlings Crab Hill Ebenezer Ffryes Green Castle Hughes Johnsons Point Sawcolts"),
      (level::county, "Barbuda", "Barbuda Barbuda Codrington"),
      (level::street, "St. John's Street", "Street Street Street Street Street Street Street Street Street Street"),
      (level::street, "St Johns Street", "Street Street Street Street Street Street Street Street Street Street"),
      (level::street, "St Mary's Street", "Street Street Street Street Street Street Street Street Street Street"),
      (level::street, "St Georges Street", "Street Street Street Street Street Street Street Street Street Street"),
      (level::street, "Sir Robin Yearwood Highway", "Pares Village Main Road Glanvilles Willikies Main Road"),
      (level::street, "Independence Avenue", "Independence Drive"),
      (level::street, "Buckleys Road", "Buckleys Road Buckleys Road Buckley's Main Road Buckley Line"),
      (level::street, "Valley Road", "Valley Road"),
      (level::street, "Nelson Street", "Nelson Street"),
    ],
    spelled_numbers: &[
      ("1st", "first"),
      ("2nd", "second"),
      ("3rd", "third"),
      ("4th", "fourth"),
      ("5th", "fifth"),
      ("6th", "sixth"),
    ],
    ..DEFAULT.index_addresses
  },
  ..DEFAULT
};
