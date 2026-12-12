# the brazil fixtures

real maps cut from geofabrik extracts by the local `<fixture>.build-fixture.sh` recipes (osmium-tool
1.14+), with the boundaries of `<fixture>.boundary-ids.txt` added whole. the harness keys each world
on the fixture's md5, so a regenerated file rebuilds on its own.

| fixture | area | md5 |
|---|---|---|
| `brazil.osm.pbf` | santos, são vicente, guarujá, cubatão | `44ba55e5d242559e6709418427ae9168` |
| `fortaleza.osm.pbf` | fortaleza, filtered to the tags the build reads | `c9c184f09f314c25c0f8d4b0ad87242e` |

a newer source moves what the scenarios pin; the santos assertions that can move carry a
`REGENERATE` note.

## the fortaleza landmarks

`fortaleza.test.rs` asks each landmark by street, number and bairro and expects the first match on
that street, within 500 m of its reference point; a comment above each landmark links the page that
confirms its address.

## licence

derivative databases of openstreetmap data, © [openstreetmap contributors](https://www.openstreetmap.org/copyright),
under the [odbl 1.0](https://opendatacommons.org/licenses/odbl/).
