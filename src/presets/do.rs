use crate::admin_level::level;

use super::{DEFAULT, extract_osm_admin_levels_preset, index_addresses_preset, preset};

const OTHER_NAMES_AND_WORDS_IN_NO_NAME: &str =
  "Rep Dom RD R D Dominican Republic No Nº Núm Número Esq Esquina Casi Entre Y Sector Ensanche \
   Urbanización Residencial Reparto Barrio Provincia Prov Municipio Distrito Municipal DM Ciudad \
   Edificio Edif Torre Apartamento Apto Apt Suite Local Piso Nivel Casa Manzana Mza Solar Km \
   Kilómetro";

pub const PRESET: preset = preset {
  iso_3166_1_alpha_2: Some("DO"),
  extract_osm_admin_levels: extract_osm_admin_levels_preset {
    admin_levels: &[
      level::country,
      level::state,
      level::county,
      level::neighborhood,
      level::street,
    ],
    ..DEFAULT.extract_osm_admin_levels
  },
  house_numbers: crate::house_number::house_number_policy {
    drop_values: &["s/n", "sn", "s/nº", "s/no", "s/n.", "s n"],
    max_digits: 4,
    allow_hash_prefix: true,
    meters_per_number: 1.0,
    ..DEFAULT.house_numbers
  },
  street_kinds: &[
    ("calle", &["c/", "c.", "cll."]),
    ("avenida", &["av.", "ave.", "avda."]),
    ("carretera", &["carr.", "ctra.", "car."]),
    ("autopista", &["aut.", "autop."]),
    ("respaldo", &["resp.", "rp."]),
    ("camino", &["cam."]),
    ("callejón", &["cjón.", "cjon."]),
    ("privada", &["priv."]),
    ("paseo", &["pso."]),
    ("circunvalación", &["circunv."]),
    ("prolongación", &["prol.", "prolong.", "prolong"]),
    ("peatón", &[]),
    ("peatonal", &[]),
    ("expreso", &["expr."]),
    ("autovía", &[]),
    ("boulevard", &["blvd."]),
    ("bulevar", &["bv."]),
    ("marginal", &["marg."]),
    ("diagonal", &["diag."]),
    ("transversal", &["transv."]),
    ("pasaje", &["pje."]),
    ("vía", &[]),
    ("rotonda", &["rot."]),
    ("plaza", &["pza."]),
    ("entrada", &["ent."]),
  ],
  index_addresses: index_addresses_preset {
    abbreviations: &[
      ("boulevard", "bulevar"),
      ("1ª", "1a"),
      ("1ª", "1ra"),
      ("1ª", "primera"),
      ("1ª", "1era"),
      ("1a", "1ra"),
      ("1a", "primera"),
      ("1a", "1era"),
      ("1ra", "primera"),
      ("1ra", "1era"),
      ("primera", "1era"),
      ("2ª", "2a"),
      ("2ª", "2da"),
      ("2ª", "segunda"),
      ("2a", "2da"),
      ("2a", "segunda"),
      ("2da", "segunda"),
      ("3ª", "3a"),
      ("3ª", "3ra"),
      ("3ª", "tercera"),
      ("3ª", "3era"),
      ("3a", "3ra"),
      ("3a", "tercera"),
      ("3a", "3era"),
      ("3ra", "tercera"),
      ("3ra", "3era"),
      ("tercera", "3era"),
      ("4ª", "4a"),
      ("4ª", "4ta"),
      ("4ª", "cuarta"),
      ("4a", "4ta"),
      ("4a", "cuarta"),
      ("4ta", "cuarta"),
      ("5ª", "5a"),
      ("5ª", "5ta"),
      ("5ª", "quinta"),
      ("5a", "5ta"),
      ("5a", "quinta"),
      ("5ta", "quinta"),
      ("6ª", "6a"),
      ("6ª", "6ta"),
      ("6ª", "sexta"),
      ("6a", "6ta"),
      ("6a", "sexta"),
      ("6ta", "sexta"),
      ("7ª", "7a"),
      ("7ª", "7ma"),
      ("7ª", "séptima"),
      ("7a", "7ma"),
      ("7a", "séptima"),
      ("7ma", "séptima"),
      ("8ª", "8a"),
      ("8ª", "8va"),
      ("8ª", "octava"),
      ("8a", "8va"),
      ("8a", "octava"),
      ("8va", "octava"),
      ("9ª", "9a"),
      ("9ª", "9na"),
      ("9ª", "novena"),
      ("9a", "9na"),
      ("9a", "novena"),
      ("9na", "novena"),
      ("10ª", "10a"),
      ("10ª", "10ma"),
      ("10ª", "décima"),
      ("10a", "10ma"),
      ("10a", "décima"),
      ("10ma", "décima"),
      ("ens.", "ensanche"),
      ("urb.", "urbanización"),
      ("res.", "residencial"),
      ("dr.", "doctor"),
      ("dra.", "doctora"),
      ("ing.", "ingeniero"),
      ("lic.", "licenciado"),
      ("prof.", "profesor"),
      ("gral.", "general"),
      ("cmdte.", "comandante"),
      ("cnel.", "coronel"),
      ("cap.", "capitán"),
      ("pte.", "presidente"),
      ("mons.", "monseñor"),
      ("hnas.", "hermanas"),
      ("hnos.", "hermanos"),
      ("fco.", "francisco"),
      ("ma.", "maría"),
      ("ml.", "manuel"),
      ("fdez.", "fernández"),
      ("hdez.", "hernández"),
      ("sta.", "santa"),
      ("sto.", "santo"),
      ("dgo.", "domingo"),
      ("ntra.", "nuestra"),
      ("sra.", "señora"),
      ("stgo.", "santiago"),
      ("pto.", "puerto"),
    ],
    level_aliases: &[
      (level::country, "República Dominicana", OTHER_NAMES_AND_WORDS_IN_NO_NAME),
      (
        level::county,
        "Azua de Compostela",
        "Azua Azua Los Jovillos Barrera Ranchería Las Yayitas El Barro Lomas Barías Puerto Viejo \
         Doña Emma Balaguer Vallejo Clavellinas La Bombita Prado Colonia Española Simón Striddels \
         Cartones Parceleros Savica Nevera Alto Flores Chapines",
      ),
      (level::county, "Estebanía", "Las Flores Los Cartones La Tunita Placer Bonito"),
      (level::county, "Las Charcas", "Palmar de Ocoa Hatillo Los Pilones"),
      (level::county, "Las Yayas de Viajama", "Orégano Grande Villarpando Hato Nuevo Cortés"),
      (
        level::county,
        "Padre Las Casas",
        "La Siembra Monte Bonito Los Fríos Hatises lima Magino Villa Ocoa Buena Vista Centro del \
         Pueblo",
      ),
      (level::county, "Pueblo Viejo", "Guayacanal Rosario Las Terreras"),
      (
        level::county,
        "Sabana Yegua",
        "Nuevo Isura Galindo Ganadero Los Cartones San Francisco de Asís Blanco Pueblo",
      ),
      (level::county, "Tábara Arriba", "Abajo La Guanábana Los Toros Sajanoa Amiama Gómez"),
      (
        level::county,
        "Galván",
        "El Salado Tamarindo Los Multis de La Piedra Hierros Sábila Arriba",
      ),
      (level::county, "Los Ríos", "Nuevo"),
      (
        level::county,
        "Neiba",
        "Neyba Batey El Palmar Isabela La Jota Guaba Teja Tanque Los Girasoles Santa Cruz Las \
         Malvinas Brisas del Cocos Coronel Francisco Alberto Caamaño Deñó Pueblo Plata Filipina \
         Cachón Seco",
      ),
      (
        level::county,
        "Tamayo",
        "Uvilla Santana Montserrat Monserrat Santa María Bárbara Villa Liberación El Cacique Alto \
         de las Flores La Sombra San José Cuaba",
      ),
      (
        level::county,
        "Villa Jaragua",
        "Alegría La Madre Brisas del El Palmar Palmarito Nuevo Cerro Palenque Alto Velo",
      ),
      (
        level::county,
        "Barahona",
        "Barahona Barahona Santa Cruz de El Cachón Batey Central La Guázara Cerro Saladillos",
      ),
      (level::county, "Enriquillo", "Arroyo Dulce Naranjal El Higüero Los blancos"),
      (level::county, "Fundación", "Pescadería Habanero"),
      (level::county, "Jaquimeyes", "Palo Alto"),
      (
        level::county,
        "La Ciénaga",
        "Baoruco Juan Esteban El Arroyo Manuel diaz Fudeco Haití Centro Viejo",
      ),
      (level::county, "Paraíso", "Los Patos Ojeda San Rafael"),
      (level::county, "Polo", "Las Auyamas"),
      (
        level::county,
        "Vicente Noble",
        "La Canoa Nuevo Los Multis Cuarenta Agrónomos Batey Paja Las Auyamas Maquitos Arriba \
         Guayacanal",
      ),
      (level::county, "Dajabón", "Dajabón Dajabón Colonia Japonesa"),
      (
        level::county,
        "Santo Domingo de Guzmán",
        "Santo Domingo Santo Domingo Santo Domingo Santo Domingo Capital DN Naco Piantini Gazcue \
         Gascue Bella Vista La Esperilla Los Prados Evaristo Morales Serrallés Paraíso Quisqueya \
         El Millón Julieta Mirador Norte Sur Los Cacicazgos Zona Ciudad Colonial Centro de los \
         Héroes La Feria La Fe Estancia Villa Juana Villa Consuelo Villa Francisca Villas \
         Agrícolas Villa María Cristo Rey Arroyo Hondo Viejo Zona Universitaria Miraflores San \
         Carlos San Juan Bosco Luperón Capotillo Gualey Espaillat Los Jardines Renacimiento \
         Honduras Jardín Botánico San Gerónimo Guachupita Cerros Carmelita Velazcasas Castellana \
         Las Praderas Portal Altos Isabela Peralejos Nuevo Palma Real Diego Isabel Cuesta Hermosa \
         Brava Buenavista III Colinas del Seminario Elena Pradera Ducado Bambúes Amanda Claudia \
         Don Honorio Amapola Condado Lila Ceiba Pinos Marina Caliche Pueblo Arrecifes Cacique \
         Costa Antillas Rocamar Caribe Paz Matahambre Manguito Embajador Santa Rosa Zurza Cañitas \
         Agrícola Guandules Agua Dulce Savio Auxiliadora Arrozal Fernández Manganagua \
         Restauradores INVI Atlántida AESA Ángeles Girasoles Redención Aida Hondonada Colina \
         Progreso Vivero Manzano Meseta Solimar Dominicanos Ausentes Miramar Gala Constelación \
         Nueva Fontana Mejoramiento Social Borojol Lahna Gautier Flores Yaquito Trueva Cementera \
         Agustinita Palmas Lomas Coplan Universitario Aurora Caminos Miguel Atarazana Lazaro \
         Antón Lugo Aguedita Primavera Vergel Julia Yuca Abril Kennedy Buenos Aires Chino \
         Agustina Sebastián Anacaona Praditos Moderna Parque Ensanchito Mar Azul Verde Clara \
         Alfimar Claret Maestros Doña Luisa",
      ),
      (level::county, "Arenoso", "El Aguacate Nuevo La Cantera Silencio"),
      (level::county, "Castillo", "Yaiba Los Lanos Maguá Puerto Rico La Mora Rabo de Chivo"),
      (level::county, "Eugenio María de Hostos", "David El Jarol La Gina"),
      (
        level::county,
        "Las Guáranas",
        "San Juan Flores El Vaticano Aguas Vivas La Berma Honduras Pueblo Nuevo Los Guandules \
         Medinas José Fino Cruce del Canal Mercedes",
      ),
      (
        level::county,
        "Pimentel",
        "Casa de Alto San Felipe Las Palmas Alegre Los Molondrones El Play Cementerio Cuaba Abajo \
         Cantan Macos",
      ),
      (
        level::county,
        "San Francisco de Macorís",
        "La Peña Pontón Las Guazumas Los Brazos El Aguacate Santa Ana Tejar Piña Jennifer \
         Capacito Martín Capotillo Centro Ciudad Ganillero Azul Ugamba Colinas Jibaritos Cuesta \
         Blanca Riveras del Jaya Juan Alberto Espinola Primaveral Bijao Doral Monte Negro \
         Getsemaní William Mieses Terranova Prikaren Médica Mirador Neftalí Laurel Campos \
         Fernández Salime Caperuza Fortuna Silencio Güira Flores Álvarez Almánzar Nuevo Villa \
         Olímpica Bella Vista Weber Real Jobo Bonito Duarte Ercilia Pepín Hormiguero Chiripos \
         Maestros Félix Taveras Golden Village Mata Larga Estates Pamela Ventura Grullón Toribio \
         Piantini Abreu Bejucos Alto Javiela Pedro Agraria Caonabo Ciruelos Guama Genimo Cristo \
         Jardines Brisas Praderas Camilo Park Cejas Indios Cenoví Palma Ensueño Arlene Madrigal \
         Abril Castellana Paseo Río Cerros",
      ),
      (
        level::county,
        "Villa Riva",
        "Guaraguao La Reforma Las Taranas El Abanico Bombillo Cruce de San Rafael Bruca Agua \
         Santa del Yuna Abreu Manguito Rodríguez Buenos Aires Feria Suárez",
      ),
      (
        level::county,
        "El Seibo",
        "El Seibo El Seibo Calle Santa Cruz del Rita Las Quinientas Villa Guerrero Peña Gómez Los \
         Hoyitos Cajuiles Retiro Capotillo Gina Andiana Mirador Colina Don Guillermo La Manicera \
         Buenos Aires Progreso Ceniza Vietnam",
      ),
      (level::county, "Miches", "Los Mameyes Villa Borinquen La Jabilla Mono Mojao Rabo de Chivo"),
      (level::county, "Bánica", "La Recta"),
      (level::county, "Comendador", "Elías Piña Guayabo"),
      (level::county, "El Llano", "San Rafael del"),
      (level::county, "Pedro Santana", "Nuevo Militar Centro de la Ciudad"),
      (
        level::county,
        "Gaspar Hernández",
        "Veragua Payio La Grandesa Maria Auxiliadora Los Filos Quezada San Ramón Veredita Hoya \
         Cerro Azul Las Colinas Antena Candor Nueva Ermita Batey Ginebra Marías Franceses Caño \
         Conserva",
      ),
      (
        level::county,
        "Moca",
        "Las Lagunas Juan López El Caimito Villa Delia Lama Batuto Carolina III Eurípides \
         Esmeralda Beverly Hills Ámbar Villas del Faridhee Estela La Milagrosa Los Maestros Don \
         Bosco Elsa Pulú Roque Dabas Pueblo Arriba Calac Flores Olga Mangos Puerto Rico Viejo \
         Maco Tibio San José Nuevo Jenny María Foro Dura",
      ),
      (level::county, "San Víctor", "Ceiba de Madera Las Flores Antonio Lambada"),
      (
        level::county,
        "El Valle",
        "San Rafael Cabao Buenos Aires Lindo La Otra Banda Capotillo Catanga Bella Vista Sano",
      ),
      (
        level::county,
        "Hato Mayor",
        "Hato Mayor Hato Mayor del Rey Yerba Buena Los Hatillos El Veinte Punta Garza Genao \
         Puerto Rico Plata Bella La Media Chiva Nuevo Cocos Gualey Las Mercedes Lindo Ondina \
         Malvinas Villa Ortega Vilorio China Green City Multis San Nicolás Gibraltar Rincón \
         Bellaco",
      ),
      (level::county, "Sabana de la Mar", "Javilla San Carlos"),
      (
        level::county,
        "Tenares",
        "El Corozal Cristo Ciudad Modelo La Grama Julián Javier Taveras Millón Jaguita Almánzar \
         Piedra Cáceres Blanco Abajo Los Hoyos Arroyo Seco Naranjos Rosado Doña Elpidia",
      ),
      (
        level::county,
        "Villa Tapia",
        "Santa Ana Galindo Los Innovadores Ciudad Modelo Ranchito Laurel",
      ),
      (level::county, "Duvergé", "Vengan Ver"),
      (level::county, "Jimaní", "El Limón Nuevo Boca de Cachón"),
      (level::county, "La Descubierta", "María Auxiliadora El Palmito"),
      (level::county, "Postrer Río", "El Otro Lado del Tierra Seca Centro Pueblo"),
      (
        level::county,
        "Higüey",
        "Salvaleón de Punta Cana Bávaro Friusa Verón Cap Villa Cerro El Ejecutivo Sajour Los \
         Cundos Ciudad Las Cayenas Cristal San Martín Porres Ana Amelia Chilo Pouriet Savica Soto \
         Caobas Monte Verde María Haití Chiquito Obispado Cambelén Francisco La Florida Centro \
         Nazaret José Luisa Perla Línea Nueva Martínez Juana Castillos Laguna Callejones Suizo \
         Mina Gaviotas Corales Hacienda",
      ),
      (
        level::county,
        "San Rafael del Yuma",
        "Boca de Yuma Bayahíbe Dominicus Lavador La Gallera Los Cocos Villa Nueva",
      ),
      (
        level::county,
        "La Romana",
        "La Romana La Romana Calle Caleta Altos de Río Dulce del Las Palmas Villa España Benjamín \
         Buena Vista San Carlos Savica Los Multis Familiares El Invi Chicago Melissa Orquídeas \
         Alacrán Nazaret Georges Don Juan Catalina Caciques Ensenada Marina Bahía Chavón Ingenio \
         Dársena Vistamar Mangos Piñas Cerezas Lagos Jardín Minitas Golf Villas VII III Costamar \
         Punta Águila Tamarindos Terrazas Tennis Barranca Caralva Vivero Cañas Molino Toronjas \
         Lomas Batey Boca Colinas Ríomar Vereda Arriba Costa Verde Cajuiles Naranjos Limones \
         Quintas Felix Alexander Rohaj",
      ),
      (
        level::county,
        "Villa Hermosa",
        "Calle La Paz Los Prados Maestros Pica Piedras Piedra Linda Torres Zorrilla Libertador \
         Renovación Mulos Cocos El Tamarindo Doña Olga Lechosa Real Brisas del Mar Cucama",
      ),
      (
        level::county,
        "Constanza",
        "Tireo La Sabina Arroyo Arriba Colonia Española Los Priki El Edén Profesores Pinos Laurel \
         Popular Envasadores",
      ),
      (
        level::county,
        "Jarabacoa",
        "Buena Vista Pinar Quemado Rincón Los Corralitos Cristo Jackeline La Plaza Jabilla Joya \
         Dorado El Florón Raúl Ruiz Trinchera Yerba Elías Santana Negro Don Bosco Venecia Domingo \
         Savio Colonia Agraria Rescate Villa Balaguer Tavito Cadriana Mirador del Jimenoa",
      ),
      (level::county, "Jima Abajo", "Rincón La Frontera Colonia María Auxiliadora"),
      (
        level::county,
        "La Vega",
        "La Vega La Vega Cutupú El Ranchito Tavera Don Juan Rodríguez Zona Curva Las Maras Los \
         Pomos Laguna Hatico San Antonio Sabana Bosco Carlos Ana Magalis Altos de Villa Francisca \
         Lotería Pedro Esmeralda Vedado Robles Arboleda Gloria Carolinas Lora Palmarito Ciudad \
         Universitaria Vista Bella Maestros Taveras Olímpica Higüero Miguel Zoilo Cooperativa \
         Real Soto Fabio Fiallo Cáceres Primavera Induveca Quinto Patio Mera Pontón Gamundi Cigua \
         Armida Brache Batista María Auxiliadora Tanque Carmelitas Nibaje Rosa",
      ),
      (
        level::county,
        "Cabrera",
        "Arroyo Salado Federico Linares La Llanada El Jamo Puerto Doña Luisa Brisas del Atlántico",
      ),
      (
        level::county,
        "El Factor",
        "Madre Vieja Los Limones Pozo La Factoría Viejo Barro Play Pueblo Nuevo Abita Cinco",
      ),
      (
        level::county,
        "Nagua",
        "San José de Matanzas Blanco Los Suburbios Nuevo Gabriela Nueva Toni Lucas El Frenito \
         Mingoye Las Quinientas La Laguna Capitalista Cacaitos Praderas Toro Cenizo Libertad \
         Quisqueyano Playita Centro del Pueblo Marcos Francisco Peña Gómez Kilómetro Cruz Buenos \
         Aires Villa Río Mar Hilario Cruce Arroyo Medio",
      ),
      (
        level::county,
        "Río San Juan",
        "Rosa Delia La Gallera Vieja Acapulco Santa Lucía Aurora El Hospital",
      ),
      (
        level::county,
        "Bonao",
        "Juma Bejucal Sabana del Puerto Jayaco Hugo Chávez Los Trinitarios María Auxiliadora \
         Caracol Amapola Cristo Villa Linda Transformadores Maestros El Ocho Banana Alegre Santa \
         Rosa Cañón Grande Jardines Bella Vista Jacaranda Clara La Salvia Prosperidad Yuna \
         Libertad Palmarito Don Marcelino Mario Tupamaros Ariana Falconbridge Mónica Crainca \
         Leónidas Concepción Las Delicias San José Felito Nena Liberación Mercedes Brisas Rico \
         Fundo Amapolas de Febrero Centro Julián Flores Platanitos",
      ),
      (
        level::county,
        "Maimón",
        "Buenos Aires Puerto Rico El Batey Hollywood Nuevo Llagal Italia Los Coquitos Raíces",
      ),
      (
        level::county,
        "Piedra Blanca",
        "Villa Sonador Nuevo Canta La Rana Caridad San Rafael Buenos Aires Los Multis",
      ),
      (level::county, "Castañuelas", "Loma de"),
      (level::county, "Guayubín", "Hatillo Palma"),
      (level::county, "Monte Cristi", "Monte Cristi Monte Cristi Montecristi San Fernando de"),
      (level::county, "Pepillo Salcedo", "Manzanillo"),
      (
        level::county,
        "Bayaguana",
        "Tormenta del Desierto Pilanconcito Villa Las Flores El Hospital Pueblo Nuevo Cristo \
         Centro La Madama Cañita Liceo",
      ),
      (
        level::county,
        "Monte Plata",
        "Monte Plata Monte Plata El Cacique La Luisa Don Juan Deán Pueblo Abajo Invi Bella Vista \
         Suizo Café Negro Lindo Vietnam Ceja Gallera Villa Zinc",
      ),
      (level::county, "Peralvillo", "Guazuma Dionisio La Placeta El Caserío Manguito"),
      (
        level::county,
        "Sabana Grande de Boyá",
        "Rincón Solo Higuerito San José Las Flores El Cementerio Los Guandules Matadero Quilombo \
         La Chamuscada Gallera Yagua Pueblo Nuevo Centro Play Ramón Rosa",
      ),
      (
        level::county,
        "Yamasá",
        "Los Botados Mamá Tingó El Recodo Ciguelillo Invi La Colorada Rincón Las Flores Nuevo \
         Horizonte Acacias Coquitos",
      ),
      (
        level::county,
        "Oviedo",
        "Los Tres Charcos Juancho Puerto Nuevo Manuel Goya Colonia Mapioro El Cajuil poblado de \
         lanzaso lanza Brigo norberge SAN ESTEBAN",
      ),
      (
        level::county,
        "Pedernales",
        "Pedernales Pedernales Calle La Altagracia Las Mercedes El Mogote Los Arroyos Aguas \
         Negras Cabo Rojo Cueva Mencia campo de aviación Jina Coquitos Mina Puerta Villa Progreso \
         Quebelo nuevo amanecer altagracianos verde miramar canales colonia Buenos Aires paso \
         sena jobos solares canal Brisal cayucos",
      ),
      (
        level::county,
        "Baní",
        "Villa Fundación Sabana Buey Sombrero Matanzas Las Calderas El Carretón Paya Salinas \
         Quijá Quieta Los Tumbaos San José Cañafistol Barías Güera Boca Canasta Río Arriba \
         Carreras Limonal Matagorda Jobos Abajo Mirador La Saona Maní Barrancones Fundo Pueblo \
         Nuevo Cajuilitos de Mayo Marías Brisas del Canal Valera Guzmán Villas Karina Cachimba \
         Flores Campeches",
      ),
      (
        level::county,
        "Nizao",
        "La Catalina Santana Don Gregorio Las Mercedes Playa Linda Lucas Díaz",
      ),
      (level::county, "Altamira", "Los Arroyos El Jamo La Catalina"),
      (level::county, "Guananico", "El Laurel"),
      (level::county, "Imbert", "Brugal La Gallera Junior"),
      (level::county, "Los Hidalgos", "El Mamey Arriba"),
      (level::county, "Luperón", "La Gallera"),
      (
        level::county,
        "Puerto Plata",
        "Puerto Plata Puerto Plata San Felipe de Costámbar Cofresí La Viara Dubeau Rigola Invi \
         Haití Playa Las Mercedes Hábitat Cuesta Amarilla Silos del Marcos Los Rieles Coquitos \
         Villa Progreso Ortega Brugal Altos Chavón Domínguez Limones Ginebra Arzeno Eduardo Brito \
         Costa Atlántica Hurtado Buenaventura Torre Alta Padre Granjero Bayardo Profesores",
      ),
      (
        level::county,
        "Sosúa",
        "Cabarete Perla Marina Abajo Los Charamicos Val Mare Lomas Mironas Hideaway Beach \
         Castillos El Batey La Explanada Hispaniola Cerros Mirador Villas Ana María Maranatha del \
         Sol Ocean Village Seahorse Ranch Nuevo Amanecer Caraibi Haven Mulata Casa Linda",
      ),
      (level::county, "Villa Isabela", "Los Chivos"),
      (level::county, "Villa Montellano", "Montellano Juan Lockward El Mango"),
      (
        level::county,
        "Las Terrenas",
        "Come Pan Caño Seco Obdulia El Almendro Abra Grande La Ceiba Pueblo de los Pescadores \
         Playa",
      ),
      (level::county, "Samaná", "Samaná Samaná Santa Bárbara de Las Galeras"),
      (
        level::county,
        "Sánchez",
        "El Catey Play Cerro Yaljú Loma de los Camachos La Plazoleta Pueblo Abajo Arriba",
      ),
      (
        level::county,
        "Bajos de Haina",
        "Quitasueño El Aguacate Cañada Cabón Los Platanitos Anacagüita Serranos INVI CEA \
         Barquecillo Villa Penca Distrito San Antonio Zona Industrial Gregorio Valle Encantado \
         Martín Quinicos Mango Sabaneta La Cerca Miramar Magdalena Libertad Planta Nuevo Amanecer",
      ),
      (
        level::county,
        "Cambita Garabitos",
        "La Torre Las Casitas Alto de los Ubaldo Agosto El Cajón Rincón Callao Piedregal Don José",
      ),
      (level::county, "Sabana Grande de Palenque", "Juan Barón"),
      (
        level::county,
        "San Cristóbal",
        "San Cristóbal San Cristóbal Niza Hato Damas Hatillo Najayo Arriba Madre Vieja Sainagua \
         Canastica Veloz Los Molina Jeringa Soto Agrónomos Moscú Peña Shalón La Suiza Guandulera \
         de Abril Puerto Rico Progreso Nolasco Sabana Toro García Leonela Brisas Edén Nova Isidro \
         Loyola Lavapié Constitución Doña Chucha Piña Favidrio Don Eligio Cambita Uribe",
      ),
      (level::county, "San Gregorio de Nigua", "Yogo Yogo Parque Industrial Itabo Puerta Blanca"),
      (
        level::county,
        "Villa Altagracia",
        "Centenario San Francisco Los Almendros Libertad El Tanque Centro del Pueblo Nuevo Tierra \
         Santa Pajarito La Colonia Nueva Invi Vista Hermosa Plata Flor de Liz Caribe Catarey \
         Batey Puerto Rico Maternidad Kilómetro",
      ),
      (
        level::county,
        "Yaguate",
        "Doña Ana Arroyo Hondo Najayo Medio Pajarito La Cabría Mojacasabe",
      ),
      (level::county, "Sabana Larga", "El Limonal"),
      (
        level::county,
        "San José de Ocoa",
        "San José de Ocoa San José de Ocoa El Pinar La Ciénaga Las Flores Nuevo Esfuerzo Luis \
         Arroyo Palma",
      ),
      (level::county, "El Cercado", "Calle"),
      (
        level::county,
        "Las Matas de Farfán",
        "La Mina Villa Carmen El Cajuil Los Cartones Cruz Uno",
      ),
      (
        level::county,
        "San Juan de la Maguana",
        "San Juan San Juan Calle Herrera Córbano Mesopotamia Santomé El",
      ),
      (level::county, "Vallejuelo", "Calle Clavelina Los Pinos"),
      (
        level::county,
        "Consuelo",
        "Puerto Príncipe La Aviación Rico El Cachipero Central Villa Verde Loma Habana Guamita \
         Los Jardines Mina",
      ),
      (level::county, "Guayacanes", "Juan Dolio Mar del Sol Metro Golf Country Club Nuevo"),
      (level::county, "Los Llanos", "San José de El Puerto La Guázara Villa Maco Las Palmas"),
      (
        level::county,
        "Quisqueya",
        "Invi La Loma Pueblo Nuevo Higuereta África El Silencio Villa Bargabina Punta Brava \
         Pajarito",
      ),
      (level::county, "Ramón Santana", "Playa Nueva Romana"),
      (
        level::county,
        "San Pedro de Macorís",
        "San Pedro de Macorís San Pedro de Macorís Ingenio Angelina Villa Magdalena La Punta \
         Pescadora Vicini Municipal El Coral Brisal Visán Garza España Naime Maranatha Progreso \
         Palo Azúcar Brisas del",
      ),
      (
        level::county,
        "Monción",
        "Cañada Grande El Cepillo Nuevo Plan Sierra Los Juncos Nuevos Mamoncito",
      ),
      (level::county, "San Ignacio de Sabaneta", "Santiago Rodríguez"),
      (
        level::county,
        "Bisonó",
        "Villa Bisonó Navarrete Pontón de Febrero Minerva San Miguel Mejía Abajo Arriba José La \
         Trinitaria Los Candelones Jalisco Rotonda Loma del Perro Estación Manolo Aurelio Tavárez \
         Justo El Abanico Jesús León Escuela Antonio Estancia Yaque",
      ),
      (level::county, "Licey al Medio", "Las Palomas Los Santana Don Pedro Arriba"),
      (
        level::county,
        "Puñal",
        "Canabacoa Abajo Arriba Estancia Nueva Los Mateo El Junco Delgadillo La Guázara Luis \
         Thomen Mediterráneo Florencia Ulises García Jardines del",
      ),
      (
        level::county,
        "Sabana Iglesia",
        "Don Pedro Balaguer La Corporación Lindo Arcilla Palo Amarillo",
      ),
      (
        level::county,
        "San José de las Matas",
        "Estrella Zarzuela Caobas El Trapiche Nuevo Ofelia Pueblo Cañada del Caimito Manuel \
         Polanco Ojo Agua Palmas Parque Turístico Los Pinos La Mansión Azcona Altos Sajoma",
      ),
      (
        level::county,
        "Santiago",
        "Santiago Santiago de los Caballeros La Canela Hato del Yaque San Francisco Jacagua \
         Universitario Herradura Álamos Pueblo Nuevo Otra Banda El Ensueño Lotería Julia Bella \
         Vista Pedro García Flumen Villa Fátima Guandules Tabacalera Cerro Alto Pepines \
         Hemisferio Zurza Trinitaria Centro Joya Baracoa Ejido Cerros Gurabo Invi Manolo Aurelio \
         Tavárez Justo Arroyo Hondo Abajo Román Simón Bolívar Fernández Olímpica Fernando Valerio \
         Embrujo III Don Nicolás Arboleda Héroes Bermúdez Magisterial Henríquez Siete Casas \
         Venecia Rieles Gloria Ciudad Satélite Antonio Jardines Libertad Altos Virella Rafey Las \
         Américas Colonias Hoyo Bartola Santos Cayenas Buenos Aires Residencias Cornielle \
         Villalona Verde Edén Buena Residencia Valle Barranquita Limonal Laureles Quintas Rincón \
         Largo Sor Ángel Parte Alta Prados Universitarios Brisas Universitarias Cienfuegos \
         Girasoles Robles Arriba Mina Tamarindo Moya Praderas Cocos Palmarito Quinigua Llanos \
         Amanecer Linda Samanes Torre Real Moraleja Ingenio Canas Alegría Jaime Mercado Emilia \
         Doña Isabel José María Municipales Flor Pantalón Reyes Carlos Molinos Carolina Ramón \
         Infante Muñeca Ventura Ulises Pérez",
      ),
      (
        level::county,
        "Tamboril",
        "Canca La Piedra Danificados de Cuesta Honda El Semiyero Manguito Arenaso Comunidad Las \
         Arromas Los Polanco Domingo Alegre Juan Genao Ico Martínez Vega Ermita Arriba Uno \
         Guazumal Haina Alto Aguacate Apontes Callejón Poloche Frank Estado Israel Palmas del \
         Valle Felipe Durán Don Manuel Cacata Carlos Díaz Manolo Dájer Río",
      ),
      (
        level::county,
        "Villa González",
        "Ingenio Abajo San Pablo Arrenquillo Cementerio Mera La Lomita Vidal Grullón Linda El \
         Pozo Pisano de Yaque",
      ),
      (
        level::county,
        "Boca Chica",
        "La Caleta Andrés Villa Olímpica Progreso Santa Lucía Campo Lindo Pirámide Las Azucenas \
         Los Cedeños Tanquecitos Coquitos Ibarra Monte Altos de Chavón Jardines Sueño Caribeño \
         Costa Marina Gardens",
      ),
      (
        level::county,
        "Los Alcarrizos",
        "Pantoja Palmarejo Villa Linda Vista Verde Las Colinas Cerros Peloteros del Cucho San \
         Francisco Nuevo Horizonte La Paz El Lebroncito Cocos Esmeralda Obras Públicas de Abril \
         Pueblo Glorias Puerto Rico Yuca Amatista Madrigal Madrid Alta José Ciudad Dios Landia \
         Rafael Rosa América Progreso Morada Americanos Lechería Leonel Fernández Laura",
      ),
      (
        level::county,
        "Pedro Brand",
        "La Guáyiga Cuaba Los Coquitos Penka Flor de Loto Brisas Eduardo Brito Marién Ciudad \
         Satélite Cocos García Vista Linda Mejoramiento Social",
      ),
      (level::county, "San Antonio de Guerra", "Centenario La Cancha Miguel Ravelo"),
      (
        level::county,
        "Santo Domingo Este",
        "San Luis El Mango Ciudad Profesor Juan Bosch Isidro Cristo Salvador Bonito Arriba La \
         Francia Hainamosa Altos de Cancino Brisal Lucerna Las Palmas Alma Rosa Maquiteria \
         Galleral Villa Faro Ozama Jardines Los Frailes Mameyes Mina Tres Ojos Lotificación del \
         Molinuevo Prado Oriental Prados Cachón Acuario Brisa Comunidades Catalanas Don Óscar \
         Mirador Monty Nancy Nadesha Regina Savica Ámbar Cumbre Viejo Enfermeras Calero Pueblo \
         Nuevo Parque Brisas Mar Doña Lucía Italia Antares Coquitos Isabelita Farallones Carlos \
         Magdelen Horizonte Primavera Ralma Capotillo María Ivette Rosal Arpe Amanda Mercedes \
         Anacaona Oriente Estrellas Bello Campo Sueño Millennium Arcoíris Inés Campana Mandinga \
         Trinitarios Carola Alba Narciza Carolina Hamarap Palmar Universo III Tito Bosque Belinda \
         Rubia Real Lomisa Cabirma Afuera Vista Hermosa Amapola Antonio Vietnam Pablo Felicidad \
         Katanga Brazos Canta Rana Moisés Cerros Puerto Rico Corales Marbella Arismar Américas \
         Bartolo Caribe Argentina Molinos Eloísa Flores Invi Dorex Moneda Amarilis Triunfadores \
         Altagracia Radiante Amanecer Maestros Pibuni FARD Fernández José Mendoza Charles \
         Buenaventura Carmen Trabajadores Ana Virginia ISSFAPOL Balaguer Invimosa Pinos Almirante \
         Batey Monserrat Solares Toronjas Edén Renacer Esfuerzo Grúa Caña Restauradores John \
         Kennedy Haití Canaán Frontera Matadero Adentro Rosales Tamarindo Flor Tropicalia Perla \
         Antillana Paseo Rosas Liberación Francisco Peña Gómez Salomé Ureña Borojol Alistados FAD \
         Nueva Jerusalén Luz Buena Ventura Aguas Locas Franconia Pensador Charlotte Jesa \
         Margarita Praderas Kolosal Educadores Kelvin Paco Delta Josué Jeanca Labrador",
      ),
      (
        level::county,
        "Santo Domingo Norte",
        "La Victoria Villa Mella Hacienda Estrella Primavera Los Guaricanos San Felipe Sabana \
         Perdida Mata de Indios El Paso Nuevo Mina Ponce Bello Hogar Las Torres Mamey Jacagua \
         Pablo Antonia Unión Mañón Doña María Metrópolis del Jardines Bambú Antonio Colinas \
         Arroyo Pinares Marjorie Sagrario Díaz Praderas Hara Carmen Malvinas Buenavista Micón \
         Batey Joaquín Altos Parque Máximo Gómez Sol Luz Cerros III Centro Fundo Santa Rosa \
         Colonia Doctores Remanso Vida Vistabella Laura Palma Germán Brisas Majagual Antillas \
         Milloncito Palmares Elio Franco Javilla Barquita Cristal Paseo Juan Paz Canaán INVI \
         Mercedes Conde Don Fabio Palmeras Llano Nueva Verde Bonito Monte Adentro Dorado Marañón \
         Carlos Álvarez Vista Javillas Diego Vietnam Martina Arkeanos Diomedes Ciudad Satélite \
         Sarah Gabriela",
      ),
      (
        level::county,
        "Santo Domingo Oeste",
        "Palavé Hato Nuevo de Manoguayabo Costa Azul Verde Villas del Café Loma Chivo Mirador El \
         Las Casas Canaán Colinas Palmar Altos Engombe Loyola Josefa Emilia Ciudad Agraria \
         Malvinas Libertador Herrera Luz Divina La Rosa Buenos Aires Hora Dios San Juan Francisco \
         Galaxia Colibrí Los Olivos Héroes Canela Holguín Caobas Palmas Benito Antillano Don \
         Bolívar Almendra Alameda Antonia Bella Colina Arroyo Bonito Cristal Esmeralda Concordia \
         Satélite Hispaniola Riveras Haina Cielo Bayona Hacienda Jiménez Pinos Roalva Trinitarios \
         Piedra Yolanny Empleados CDEEE Buenas Noches Caballona Villa Carolina Horizonte Ogando \
         Altagracia Bienvenido Presidente Antonio Guzmán Fernández Marina Alberto Mota Popular",
      ),
      (level::county, "Cevicos", "La Cueva El Cruce del Segundo Mora Centro Pueblo"),
      (
        level::county,
        "Cotuí",
        "Calle Zambrana Abajo Libertad San Martín de Porres Los Españoles Acapulco Santa Cruz La \
         Yagua Mineros Algodones Yuca Cajuiles Cocos El Centro Fortuna Vietnam Tamarindo Gallera \
         Buenos Aires María Cristina Villa Progreso Multis Sabana Medio",
      ),
      (level::county, "Fantino", "El Malecón Aurora Los Rosarios Maestros Juan Castaño"),
      (
        level::county,
        "Villa La Mata",
        "Angelina Bija Inespre Amor Paz El Limpio Monte Adentro Canal Los Higueros Soledad Goyos \
         Indrhi Las Sabanas de Conuco Pueblo Nuevo Chinola",
      ),
      (
        level::county,
        "Esperanza",
        "José Francisco Peña Gómez Nuevo Los Patitos El Edén de Mayo Vista Hermosa Villa Flores \
         Muñoz Salomé Ureña San Buenos Aires Clase",
      ),
      (
        level::county,
        "Laguna Salada",
        "Jaibón Lindo Las Flores INVI Entrada de la Caya Pueblo Nuevo Puerto Rico Curva",
      ),
      (level::county, "Mao", "Santa Cruz de Guatapanal Pueblo Nuevo Amina"),
      (level::street, "Avenida Juan Pablo Duarte", "Calle"),
      (level::street, "Avenida Duarte", "Calle"),
      (level::street, "Avenida 27 de Febrero", "Avenida 27 de Febrero Calle"),
      (level::street, "Avenida Independencia", "Calle"),
      (level::street, "Avenida Libertad", "Calle"),
      (level::street, "Avenida Mella", "Calle"),
      (level::street, "Avenida Ramón Matías Mella", "Calle"),
      (level::street, "Avenida Francisco del Rosario Sánchez", "Calle"),
      (level::street, "Avenida Sánchez", "Calle"),
      (level::street, "Avenida Pedro Clisante", "Calle"),
      (level::street, "Avenida Gregorio Luperón", "Calle"),
      (level::street, "Avenida Hermanas Mirabal", "Calle"),
      (level::street, "Avenida Constitución", "Avenida Constitución"),
    ],
    spelled_numbers: &[
      ("1", "uno"),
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
  suppress_equal_admin_level_names: true,
  ..DEFAULT
};
