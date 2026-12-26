# the countries

one folder per country, named by its iso code, and one test that asks them all:

| file | what it is |
|---|---|
| `<iso>/geocode-parameters.csv` | the addresses the country must answer |
| `<iso>/<iso>.osm.pbf` | the map they are asked on |
| `<iso>/readme.md` | the known cases of bad quality |
| `<iso>/*.test.rs` | scenarios of that country alone, only brazil and costa rica have them |
| `quality.test.rs` | the list of the countries and the test each one gets |

to run one country, or every one:

```bash
cargo test --test 02_countries quality::br:: -- --ignored --nocapture
cargo test --test 02_countries quality:: -- --ignored --nocapture
```

## csv format

one address per row, commas between the columns, quotes around the three columns of text:

```csv
input_query,expected_first_friendly_name,expected_first_coordinates,quality_factor,compound_number,wrong_area,wrong_city,wrong_number,wrong_street,reverse_quality_factor,reverse_wrong_street,not_covered
"RUA BARAO DE ARACATI 341 s/n FORTALEZA-CE","Rua Barão de Aracati, 341, Meireles, Fortaleza, Ceará, Brasil, 60115-080","-3.7244,-38.50905",134,0,1,0,0,0,2,0,0
```

each row is asked twice: by the address, and by the coordinates of its place. the columns of the second
one start with `reverse_`.

| column | value | what it means |
|---|---|---|
| `input_query` | text | the address asked |
| `expected_first_friendly_name` | text | the right name of the first answer: `street, number, neighbourhood, city, district, state, country, post code`, with no number, neighbourhood, district or post code when there is none. equal names are written once where the preset of the country writes them once |
| `expected_first_coordinates` | `latitude,longitude` | the right place |
| `quality_factor` | integer | how far the first answer is from the right place, in steps of 10 m: `1` is up to 10 m, `2` up to 20 m, and so on with no limit. the higher, the worse |
| `compound_number` | `0` or `1` | the number expected has a hyphen, such as 5-75, and the answer has another one or none |
| `wrong_area` | `0` or `1` | the neighbourhood, the district, the state or the country is another one or is missing, or the city or the state is written twice |
| `wrong_city` | `0` or `1` | the city is another one or is missing |
| `wrong_number` | `0` or `1` | the number is another one or is missing, or there is one where none is expected |
| `wrong_street` | `0` or `1` | the street is another one or is missing |
| `reverse_quality_factor` | integer | the same as `quality_factor`, for the nearest answer on the right street. `0` when the street is not answered |
| `reverse_wrong_street` | `0` or `1` | the right street is not among the answers |
| `not_covered` | `0` or `1` | the map does not hold the place: the row is not asked, the other numbers are `0`, and the name and the coordinates can be empty |

the first three columns are what is right, and never change to fit an answer. the other ones are what
geolite answers today: the test fails when any of them gets worse or better, and writes the new value to
put in the file.

## licence

derivative databases of openstreetmap data, © [openstreetmap contributors](https://www.openstreetmap.org/copyright),
under the [odbl 1.0](https://opendatacommons.org/licenses/odbl/).
