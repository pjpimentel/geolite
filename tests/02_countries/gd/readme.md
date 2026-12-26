# grenada

41 addresses in the six parishes, in carriacou and in petite martinique: kfc restaurants (lines 2 to 4), the national
stadiums (lines 5, 6), the embassy of the united states (line 7), public buildings, such as the houses of parliament,
the general hospital, the development bank, two police stations and the museum of carriacou (lines 8 to 10, 29, 32, 41),
and banks, shops, pharmacies, offices and streets (the other lines). there is no mcdonald's in the map of the country.

every place was checked against a second map, and is the position that map gives to it, or to the street on lines 37 and
38. that map also writes the street of every line, in the address of the place or beside its position, but the one of
line 36: it names that road only farther east. it writes the numbers of lines 11, 22 and 34, the only ones found. the
name expected is the one of openstreetmap: its street, and the parish that holds the place. there `Melville Street` is
`Bruce Street` (line 10), the main road of lance aux epines is `Point Drive` (lines 7, 25), `True Blue Road` is `True
Blue Drive` (lines 22, 23), `Seaton Browne St` is `Seaton Brown Street` (line 26), `Paterson Street` is `Patterson
Street` (line 41) and the main street of petite martinique is `Petite Martinique Road` (line 42).

the only areas of the map are the six parishes and carriacou and petite martinique (level 6). st. george's, grenville
and the other towns and villages are points, so they are other names of their parish.

## known quality problems

the lines are the ones of `geocode-parameters.csv`.

1. the second map calls `Melville Street` the whole street along the esplanade, and openstreetmap calls its south part `Bruce Street`: the north part is answered, 410 m away (line 10)
2. a street asked without a number answers at its middle, up to 1.2 km away on the eastern road (lines 4, 6, 7, 20, 23, 36, 41)
3. the map has nine house numbers drawn as points in the whole country, so a number is placed by estimate from the start of the street: `1 Main Street, Sauteurs` answers the other end of it, 520 m away (line 34)
4. on the map of the whole country, a town alone answers a street with its name, as `Grenville` or `Gouyave`; with a street before it, it is read as its parish (no line of the csv)
5. on the map of the whole country, `Grenada` and `St. George, Grenada` alone answer `Mallfoot`: 30 places around new hampshire have `GRENADA` written as their post code in openstreetmap (no line of the csv)
