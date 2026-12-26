use crate::admin_level::level;

use super::{DEFAULT, extract_osm_admin_levels_preset, index_addresses_preset, preset};

pub const PRESET: preset = preset {
  iso_3166_1_alpha_2: Some("PY"),
  extract_osm_admin_levels: extract_osm_admin_levels_preset {
    name_priority: &["name:es", "name"],
    admin_levels: &[
      level::country,
      level::state,
      level::county,
      level::municipality,
      level::city,
      level::street,
    ],
  },
  house_numbers: crate::house_number::house_number_policy {
    drop_values: &["s/n", "sn", "s/nº", "s/no", "s/n.", "s n"],
    meters_per_number: 1.0,
    ..DEFAULT.house_numbers
  },
  street_kinds: &[
    ("avenida", &["av.", "avda.", "ave.", "avd."]),
    ("pasaje", &["pje.", "psje.", "pas."]),
    ("ruta", &["rta."]),
    ("camino", &["cno.", "cam."]),
    ("boulevard", &["blvd.", "bvar.", "bv."]),
    ("bulevar", &["bvar.", "bv.", "blvd."]),
    ("circunvalación", &["circunv."]),
    ("acceso", &["acc."]),
    ("colectora", &["colec."]),
    ("diagonal", &["diag."]),
    ("autopista", &["autop."]),
    ("peatonal", &["peat."]),
    ("plaza", &["pza.", "plz."]),
    ("prolongación", &["prol."]),
  ],
  index_addresses: index_addresses_preset {
    abbreviations: &[
      ("mcal.", "mariscal"),
      ("tte.", "teniente"),
      ("cnel.", "coronel"),
      ("gral.", "general"),
      ("pdte.", "presidente"),
      ("dr.", "doctor"),
      ("sta.", "santa"),
      ("sto.", "santo"),
      ("almte.", "almirante"),
      ("alte.", "almirante"),
      ("arq.", "arquitecto"),
      ("avn.", "aviación"),
      ("cap.", "capitán"),
      ("cmdte.", "comandante"),
      ("cte.", "comandante"),
      ("cnl.", "coronel"),
      ("crnel.", "coronel"),
      ("dpto.", "departamental"),
      ("dra.", "doctora"),
      ("fdo.", "fernando"),
      ("gdor.", "gobernador"),
      ("gob.", "gobernador"),
      ("grl.", "general"),
      ("hno.", "hermano"),
      ("hnos.", "hermanos"),
      ("ing.", "ingeniero"),
      ("int.", "intendente"),
      ("lic.", "licenciado"),
      ("may.", "mayor"),
      ("mons.", "monseñor"),
      ("my.", "mayor"),
      ("mtro.", "maestro"),
      ("nac.", "nacional"),
      ("ntra.", "nuestra"),
      ("pbro.", "presbítero"),
      ("pres.", "presidente"),
      ("prof.", "profesor"),
      ("prof.", "profesora"),
      ("pte.", "presidente"),
      ("pto.", "puerto"),
      ("rca.", "república"),
      ("reg.", "regimiento"),
      ("rgto.", "regimiento"),
      ("sgto.", "sargento"),
      ("sold.", "soldado"),
      ("sra.", "señora"),
      ("sr.", "señor"),
      ("stma.", "santísima"),
    ],
    level_aliases: &[
      (level::city, "Asunción", "ASU"),
      (level::city, "Ciudad del Este", "CDE"),
      (level::city, "Pedro Juan Caballero", "PJC"),
      (level::city, "Mariano Roque Alonso", "MRA"),
      (level::city, "Teniente 1° Manuel Irala Fernández", "Lolita Campo Aceval"),
      (level::city, "Villa Hayes", "Pozo Colorado"),
      (level::city, "Mariscal Estigarribia", "Neuland"),
      (level::city, "Arquitecto Tomás Romero Pereira", "María Auxiliadora"),
      (
        level::state,
        "Caaguazú",
        "Coronel Oviedo Carayaó Nueva Londres San José de los Arroyos Doctor Juan Eulogio \
         Estigarribia Juan Sinforiano Bogarín Yhú Vaquería Doctor Juan Manuel Frutos Yhovy \
         Raúl Arsenio Oviedo Toledo José Domingo Ocampos Tres de Febrero Tembiaporá Simón \
         Bolívar Cecilio Báez Santa Rosa del Mbutuy Repatriación",
      ),
      (
        level::state,
        "Departamento de Cordillera",
        "Caacupé Atyrá Arroyos y Esteros Tobatí San Bernardino Altos Emboscada Eusebio Ayala \
         Piribebuy Isla Pucú Primero de Marzo San José Obrero Caraguatay Santa Elena Mbocayaty \
         del Yhaguy Itacurubí de la Cordillera Juan de Mena Valenzuela",
      ),
      (
        level::state,
        "San Pedro",
        "San Pedro de Ycuamandyyú San Estanislao General Elizardo Aquino Villa del Rosario \
         Itacurubí del Rosario Choré Liberación General Isidoro Resquín Lima Nueva Germania \
         Guayaibí Yataity del Norte Unión 25 de Diciembre Capiibary Yrybucuá Santa Rosa del \
         Aguaray Tacuati",
      ),
      (
        level::state,
        "Concepción",
        "Horqueta Belén Loreto San Carlos del Apa Paso Barreto Vallemí Arroyito",
      ),
      (
        level::state,
        "Itapúa",
        "Edelira Carlos Antonio López Coronel Bogado General Artigas Capitán Meza Itapúa Poty \
         Puerto Triunfo",
      ),
      (
        level::state,
        "Guairá",
        "Natalicio Talavera Capitán Mauricio José Troche Mbocayaty del Guairá Yataity del \
         Guairá Ñumí José A. Fassardi San Roque González de Santa Cruz Coronel Martínez Iturbe \
         Itapé Doctor Botrell San Salvador Borja Paso Yobái",
      ),
      (
        level::state,
        "Departamento de Paraguarí",
        "General Bernardino Caballero La Colmena San Roque González de Santa Cruz Quiindy \
         Caapucú Acahay Ybycuí Quyquyhó Tebicuary-mí Mbuyapey",
      ),
      (
        level::state,
        "Misiones",
        "Villa Florida San Miguel San Patricio Santiago Ayolas Corateí",
      ),
      (
        level::state,
        "Ñeembucú",
        "Humaitá Paso de Patria General José Eduvigis Díaz Mayor José de Jesús Martínez \
         Laureles Villalbín Alberdi Villa Oliva San Juan Bautista del Ñeembucú Zanja Rugua",
      ),
    ],
    spelled_numbers: &[
      ("1", "primero"),
      ("2", "dos"),
      ("3", "tres"),
      ("4", "cuatro"),
      ("5", "cinco"),
      ("6", "seis"),
      ("7", "siete"),
      ("8", "ocho"),
      ("9", "nueve"),
      ("10", "diez"),
      ("11", "once"),
      ("12", "doce"),
      ("13", "trece"),
      ("14", "catorce"),
      ("15", "quince"),
      ("16", "dieciséis"),
      ("17", "diecisiete"),
      ("18", "dieciocho"),
      ("19", "diecinueve"),
      ("20", "veinte"),
      ("21", "veintiuno"),
      ("22", "veintidós"),
      ("23", "veintitrés"),
      ("24", "veinticuatro"),
      ("25", "veinticinco"),
      ("26", "veintiséis"),
      ("27", "veintisiete"),
      ("28", "veintiocho"),
      ("29", "veintinueve"),
      ("30", "treinta"),
      ("31", "treinta y uno"),
    ],
    ..DEFAULT.index_addresses
  },
  ..DEFAULT
};
