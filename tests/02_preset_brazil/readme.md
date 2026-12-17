# the brazil fixtures

real maps cut from geofabrik extracts by the local `<fixture>.build-fixture.sh` recipes (osmium-tool
1.14+), with the boundaries of `<fixture>.boundary-ids.txt` added whole. the harness keys each world
on the fixture's md5, so a regenerated file rebuilds on its own.

| fixture | area | md5 |
|---|---|---|
| `brazil.osm.pbf` | santos, são vicente, guarujá, cubatão | `44ba55e5d242559e6709418427ae9168` |
| `fortaleza.osm.pbf` | fortaleza, filtered to the tags the build reads | `c9c184f09f314c25c0f8d4b0ad87242e` |

a newer source moves what the scenarios pin; the assertions that can move carry a
`REGENERATE` note.

## the quality parameters

`quality_parameters.csv` holds one address per row, named by its line in the file: the
`input_pbf_file` it is asked on, `skip_test` and `skip_reverse_test` (0 asks it, anything above 0
skips it), the `input_query`, the `expected_first_friendly_name` the first match must answer whole,
the `expected_first_coordinates` (`latitude,longitude`) of the reference point and the
`coordinates_tolerance_radius_in_meters` the first match must be within of it. the radius is the
smallest multiple of 10 that holds the answer today in both directions, so a point that moves is
caught: a change that moves one on purpose widens its radius in the same patch.

`quality_parameters.test.rs` asks the table both ways: the address, whose first match must be the
expected one, and the reference point, which must answer the street of the address among its
matches, within the tolerance. the number and the order are not asked of the point: it sits on the
building, so another street can be nearer to it.

each test reads the whole file and takes one base at a time: it fails if the pbf is missing, asks
every row of the base on the cli and on the http api, which must answer the same, and fails after
the last row with every miss of that base. to see the result of each row as it runs:

```bash
cargo test --test 02_preset_brazil quality_parameter -- --ignored --nocapture
```

the rows skipped today, by the address:

| query | answer today | cause |
|---|---|---|
| avenida washington soares 1321, fortaleza | ~5.6 km away | osm holds the number on a building and the extraction reads only nodes; the avenue also carries two numberings, so the interpolation between 1280 and 1370 lands kilometres away |
| avenida presidente castelo branco 255, fortaleza | ~5.9 km away | osm holds the number on a building and the extraction reads only nodes |
| avenida ana costa 549, santos | 464 in vila matias, 2.9 km away | osm writes avenida anna costa in gonzaga and avenida ana costa in vila matias |
| avenida bartolomeu de gusmao 15, santos | a homonym in guarujá | osm writes bartholomeu, so the strict query finds only the names without the h |
| avenida bartolomeu de gusmao 192, santos | the convention centre | osm writes bartholomeu, and names avenida rei pelé the stretch that holds the number |
| avenida doutor claudio luis da costa 50, santos | the street of the same name | osm writes luiz on the avenue and luís on the street |

and by the reference point, each one deep in a block, with ten other ways nearer than its street:

| address | street |
|---|---|
| avenida washington soares 1321, fortaleza | 441 m away |
| rua oswaldo cruz 197, santos | 202 m away |

## licence

derivative databases of openstreetmap data, © [openstreetmap contributors](https://www.openstreetmap.org/copyright),
under the [odbl 1.0](https://opendatacommons.org/licenses/odbl/).
