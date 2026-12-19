# the countries

one folder per country, named by its iso code, and one code that asks them all:

| file | what it is |
|---|---|
| `<iso>/geocode-parameters.csv` | the addresses the country must answer |
| `<iso>/<iso>.osm.pbf` | the map they are asked on |
| `<iso>/*.test.rs` | scenarios of that country alone, only brazil has them |
| `quality.test.rs` | the list of the countries and the tests each one gets |

to add a country:

1. write `<iso>/geocode-parameters.csv`.
2. cut `<iso>/<iso>.osm.pbf` around its addresses.
3. add the iso code to `countries!` in `quality.test.rs`. a folder left out of the list fails a test.

to run one country, or every one:

```bash
cargo test --test 02_countries quality::py:: -- --ignored --nocapture
cargo test --test 02_countries quality:: -- --ignored --nocapture
```

## the maps

real maps cut from geofabrik extracts by local recipes (osmium-tool 1.14+), with the boundaries of
`<fixture>.boundary-ids.txt` added whole. the harness keys each world on the fixture's md5, so a
regenerated file rebuilds on its own.

| fixture | area | md5 |
|---|---|---|
| `br/br.osm.pbf` | santos, são vicente, guarujá, cubatão, the whole of fortaleza, and about 0.75 km around twenty addresses of the country | `a879f6555ead1efbae3d9977c5f7fc07` |
| `ar/ar.osm.pbf` | about 0.75 km around twenty addresses of argentina | `4540da9b8320ff11b6767fd5ff6eb1a8` |
| `bo/bo.osm.pbf` | about 0.75 km around twenty addresses of bolivia | `fe3a3ca2de45ce0287ce755912f7bdfe` |
| `cl/cl.osm.pbf` | about 0.75 km around twenty addresses of chile | `7c1beffff2f2ba931ae20ac51daae5a5` |
| `co/co.osm.pbf` | about 0.75 km around twenty addresses of colombia | `c63bced2f18261d78afecd0b4182278e` |
| `ec/ec.osm.pbf` | about 0.75 km around twenty addresses of ecuador | `8a7b719438c94536404d206b1cedf7ab` |
| `gf/gf.osm.pbf` | about 0.75 km around twenty addresses of french guiana | `2d2b6c358d4739512ea27afd88eb3e4d` |
| `gy/gy.osm.pbf` | about 0.75 km around twenty addresses of guyana | `87c43c75cc61985e203198c775d2680d` |
| `pe/pe.osm.pbf` | about 0.75 km around twenty addresses of peru | `2562f2e169d2d5520382c470d4d230b0` |
| `py/py.osm.pbf` | about 0.75 km around twenty addresses of paraguay | `7325dc07f8478d57027afa4484ecccf0` |
| `sr/sr.osm.pbf` | about 0.75 km around twenty addresses of suriname | `4a2481ecf52ee086d955bef5a3161a34` |
| `uy/uy.osm.pbf` | about 0.75 km around twenty addresses of uruguay | `f201e14c71dc2adbd2d51dce50050df0` |
| `ve/ve.osm.pbf` | about 0.75 km around twenty addresses of venezuela | `898e36716a9d2f7409502ef9cac12c9c` |

`br/br.osm.pbf` is also the map of the scenarios of brazil and of `01_general`, which pin its counts.
santos with its neighbours and fortaleza are there whole, every named street and every number on a node.

every map is cut from one source by `countries.build-fixture.sh` and holds only what the build reads:

| kept | with the tags |
|---|---|
| the named streets, squares and neighbourhoods | name, `highway`, `place`, `building`, `ref` and the post code |
| the nodes with a house number | `addr:housenumber` and `addr:street` |
| the administrative boundaries of the addresses, whole | name, `admin_level`, `boundary`, `type`, the iso codes and the post code |

the buildings, the unnamed ways and every other tag are left out. **the number of a house drawn as a
building is not in the maps**, as the extraction reads only nodes: a change that reads buildings has to
cut the maps again, with the list of `slim.py` in the recipe widened.

the lines of the boundaries are thinned to 30 m. a boundary the thinning would break keeps more of its
nodes, and the cities of brazil and the areas below them keep every one. french guiana counts as a
country here.

a newer source moves what the scenarios pin; the assertions that can move carry a
`REGENERATE` note.

## the parameters

one address per row, named by its line in the file:

| column | what it holds |
|---|---|
| `input_query` | the address asked |
| `expected_first_friendly_name` | the name the first match must answer whole |
| `expected_first_coordinates` | `latitude,longitude` of the reference point |
| `coordinates_tolerance_radius_in_meters` | how far from the point the first match may be |
| `known_miss` | why the address is not answered right today, empty when it is |
| `known_reverse_miss` | the same for the reference point |

the radius is the smallest multiple of 10 that holds the answer today in both directions, so a point
that moves is caught: a change that moves one on purpose widens its radius in the same patch.

each country is asked both ways: the address, whose first match must be the expected one, and the
reference point, which must answer the street of the address among its matches, within the
tolerance. the number and the order are not asked of the point: it sits on the building, so another
street can be nearer to it. the cli and the http api must answer the same.

a known miss is asked too, and fails the test once it is answered right, so the mark is cleared in the
patch that fixes it. its causes:

| cause | what happens |
|---|---|
| `compound_number` | a number such as 5-75 is dropped or cut |
| `wrong_number` | the street is right and answers another number, being too short for the one asked or cut in stretches |
| `wrong_area` | the street and the number are right, under other areas |
| `wrong_street` | another street, or an area, of the same city answers first |
| `wrong_city` | another city answers first |
| `far_from_the_point` | the name is right and the point is too far; by the reference point, its street is not among the answers |
| `not_covered` | the map does not hold the place, so the row is not asked |

the `not_covered` ones are in pernambuco outside recife, maranhão, aquiraz and maranguape. an empty name or
point is one no source settled.

### south america

the last twenty rows of each country are ten public offices (town halls, courts, ministries, police
stations, embassies), five sights and five hotels, in this order. the name
of the place is not in the row, only its address: a base does not hold places.

the street, the number and the point are the ones openstreetmap writes on the place, the source of the
base, so a row checks what geolite does with the data and not the data. the areas expected are the
ones that hold the point.

### fortaleza and santos

what is behind their known misses, by the address:

| query | answer today | cause |
|---|---|---|
| avenida washington soares 1321, fortaleza | ~5.6 km away | osm holds the number on a building and the extraction reads only nodes; the avenue also carries two numberings, so the interpolation between 1280 and 1370 lands kilometres away |
| avenida presidente castelo branco 255, fortaleza | ~5.9 km away | osm holds the number on a building and the extraction reads only nodes |
| avenida ana costa 549, santos | 464 in vila matias, 2.9 km away | osm writes avenida anna costa in gonzaga and avenida ana costa in vila matias |
| avenida bartolomeu de gusmao 15, santos | a homonym in guarujá | osm writes bartholomeu, so the strict query finds only the names without the h |
| avenida bartolomeu de gusmao 192, santos | the convention centre | osm writes bartholomeu, and names avenida rei pelé the stretch that holds the number |
| avenida doutor claudio luis da costa 50, santos | the street of the same name | osm writes luiz on the avenue and luís on the street |
| RUA BARAO DE ARACATI 341 s/n FORTALEZA-CE | the same number in aldeota, 1.3 km away | the number is interpolated on two stretches of the street, and the wrong one answers first |
| RUA CONEGO DE CASTRO 5548 5548 FORTALEZA-CE | the same number in parangaba, 2 km away | osm writes rua on one stretch and avenida on the one that holds the number |
| R FRANCISCA MARIA DA CNC 1545 360 FORTALEZA-CE | rua maria francisca, 14.3 km away | `CNC` is conceição, which the preset does not abbreviate |

and by the reference point, each one deep in a block, with ten other ways nearer than its street:

| address | street |
|---|---|
| avenida washington soares 1321, fortaleza | 441 m away |
| rua oswaldo cruz 197, santos | 202 m away |

## licence

derivative databases of openstreetmap data, © [openstreetmap contributors](https://www.openstreetmap.org/copyright),
under the [odbl 1.0](https://opendatacommons.org/licenses/odbl/).
