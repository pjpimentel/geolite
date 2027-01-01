# dominican republic

78 addresses in the 31 provinces and the distrito nacional: the national palace, ministries, the central bank,
the supreme court and the congress (lines 2 to 9), embassies (lines 10 to 15), the baseball stadiums (lines 22
to 25), mcdonald's restaurants (lines 26 to 33), town halls (lines 34 to 37, 39, 40, 42, 44, 45, 50, 52, 61,
64, 66, 67, 72, 76), and banks, hospitals, theatres, museums and other public places (the other lines).

every place was checked against a second map, and is the position that map gives to it, often the building and
not its door on the street. a house number that map does not show was left out of the address, as the ones of
the embassy of spain and of the mcdonald's of charles de gaulle (lines 11, 29). the name expected is the one
of openstreetmap: its street, and the areas that hold the place. the corners and the sectors in the addresses
are the ones the places write.

the provinces and the municipalities are the only areas with a boundary for most of the country. the sectors,
such as `Piantini` or `Gazcue`, and the towns inside a municipality, such as `Bávaro`, are points in the map:
they find the municipality that holds them, and are not written in the answer. the few sectors drawn as an
area, such as `El Vergel`, are.

the map comes from the `haiti-and-domrep` extract of geofabrik. the test of this country is `quality::do_`,
with an underscore, since `do` is a word of rust.

## known quality problems

the lines are the ones of `geocode-parameters.csv`.

1. the street of the corner is searched as part of the name, and answers first when it fits better (line 2); it is planned in `changelog.md`, with the intersections
2. a number the map does not have, on an avenue split in stretches, answers in the stretch that holds any other number, and not in the one nearest to the place (lines 5, 16)
3. an avenue that crosses a sector drawn as an area can answer in it, asked with another sector or with none (lines 6, 22)
4. another street of the same city fits the name asked better than the one of the place, which the map names in full or with another kind: `carretera mella`, `calle duarte`, `calle mella`, `carretera sánchez` (lines 34, 35, 62, 79)
5. an avenue with a road number in the map loses to its own prolongation (line 48)
6. a street with no kind in the map, asked with `calle`, loses to a street named after the city, `Calle San Juan de la Maguana` of bonao, 88 km away (line 56); on the map of the whole country it is found
7. a number the map does not have is placed by estimate, up to 4.1 km away (lines 4, 26, 38, 49, 57)
8. a street asked without a number answers at its middle, up to 4.3 km away (lines 7, 9, 28, 30, 32, 47)
9. the street of the address is too far from the place, and is not among the ones the coordinates answer (line 22)
10. ensanche naco is drawn as three areas with one name and three post codes, and `avenida tiradentes 22, ensanche naco` can answer the one of the other side (no line of the csv, which has no column for the post code)
11. on the map of the whole country, a street of a provincial capital can answer in a smaller town of the province: `calle emilio prud'homme, azua` answers in estebanía (no line of the csv, whose map holds only the surroundings of its places)
