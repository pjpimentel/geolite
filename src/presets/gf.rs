use crate::admin_level::level;

use super::{DEFAULT, extract_osm_admin_levels_preset, index_addresses_preset, preset};

pub const PRESET: preset = preset {
  iso_3166_1_alpha_2: Some("GF"),
  extract_osm_admin_levels: extract_osm_admin_levels_preset {
    name_priority: &["name:fr", "name"],
    admin_levels: &[level::country, level::state, level::city, level::street],
  },
  house_numbers: crate::house_number::house_number_policy {
    drop_values: &["s/n", "sn", "s/nº", "s/no", "s/n.", "s n"],
    shapes: crate::house_number::policy::COMPOUND_SHAPES,
    meters_per_number: 5.0,
    ..DEFAULT.house_numbers
  },
  street_kinds: &[
    ("rue", &["r."]),
    ("avenue", &["av.", "ave."]),
    ("impasse", &["imp."]),
    ("allée", &["all."]),
    ("chemin", &["ch.", "che.", "chem."]),
    ("route", &["rte."]),
    ("boulevard", &["bd.", "bld.", "blvd.", "boul."]),
    ("place", &["pl."]),
    ("lotissement", &["lot."]),
    ("résidence", &["res."]),
    ("square", &["sq."]),
    ("sentier", &["sent."]),
    ("passage", &["pass."]),
    ("piste", &["pst."]),
    ("carrefour", &["carr."]),
    ("promenade", &["prom."]),
    ("ruelle", &["rle."]),
  ],
  index_addresses: index_addresses_preset {
    abbreviations: &[
      ("adj.", "adjudant"),
      ("am.", "amiral"),
      ("cap.", "capitaine"),
      ("cne.", "capitaine"),
      ("cdt.", "commandant"),
      ("col.", "colonel"),
      ("dr.", "docteur"),
      ("frs.", "frères"),
      ("gal.", "général"),
      ("gen.", "général"),
      ("gouv.", "gouverneur"),
      ("lt.", "lieutenant"),
      ("mal.", "maréchal"),
      ("me.", "maître"),
      ("mgr.", "monseigneur"),
      ("mme.", "madame"),
      ("pdt.", "président"),
      ("pres.", "président"),
      ("pr.", "professeur"),
      ("prof.", "professeur"),
      ("rd.", "départementale"),
      ("rn.", "nationale"),
      ("sgt.", "sergent"),
      ("st.", "saint"),
      ("ste.", "sainte"),
    ],
    level_aliases: &[
      (level::state, "Guyane", "Française French Guiana"),
      (
        level::city,
        "Cayenne",
        "Mont Lucas Cité Zéphir Massel Grant Zunève Novaparc Hibiscus Collery Village Chinois",
      ),
      (level::city, "Macouria", "Tonate Soula Préfontaine Belle Humeur Belle Terre"),
      (level::city, "Mana", "Javouhey Charvein Acarouany Angoulême"),
      (level::city, "Maripasoula", "Djakata Abdallah Butte Sophie La Crique La Montagne"),
      (
        level::city,
        "Matoury",
        "Stoupan Matoupan Macrabo Mogès Cogneau Lamirande Balata Barbadine Concorde Cecilia \
         Copaya Sainte-Rose de Lima Chaumière Morthium",
      ),
      (level::city, "Montsinéry-Tonnegrande", "Quesnel"),
      (level::city, "Papaichton", "Loka Assissi"),
      (level::city, "Remire-Montjoly", "Beau Soleil Âmes Claires"),
      (level::city, "Roura", "Cacao Dacca Favard Eskol"),
      (level::city, "Régina", "Kaw"),
      (
        level::city,
        "Saint-Laurent-du-Maroni",
        "Saint-Jean Espérance Djakata Vietnam Baka Amapa Sables Blancs Paul Isnard",
      ),
    ],
    ..DEFAULT.index_addresses
  },
  ..DEFAULT
};
