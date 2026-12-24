# honduras

the addresses are the ones of the mcdonald's restaurants (lines 2 to 4, 6 to 8, 13 to 15, 18, 19, 21), of the embassies
(lines 9 to 12), of the offices of the teachers' pension institute (lines 5, 16, 24), of the tax service (lines 20, 23,
26) and of the ministry of labour (lines 17, 25, 27, 28), of a hospital (line 22) and of a shopping centre (line 29), some
of them shortened. the places are the ones of a second map, and agree within 50 m with the ones published by mcdonald's;
the streets are the ones openstreetmap has beside them.

the geofabrik extract misses two ways of the sea border, 384124908 and 1456597332, so honduras, cortés, choluteca and
puerto cortés never close in it. the fixture was cut from the extract plus a straight way between the nodes 8659338519 and
1906008030, and another between the nodes 3876519825 and 9264818526.

## known quality problems

the lines are the ones of `geocode-parameters.csv`.

1. a street given by a number between two others, or by the crossing of two streets, answers another street or the city alone (lines 3, 16, 17, 20, 22, 27)
2. the name of a barrio, a colonia or a shop is in no area of the map, so a street or a city that carries one of its words, or the city alone, answers first (lines 12, 14, 15, 26, 27, 28)
3. a street asked without its quadrant answers in another one, such as `1a Calle SE` for `1a Calle NE` (line 23)
4. a number past the last one the length of the street allows answers as that last one (line 10)
5. a street asked without a number answers at its middle, far from the place (lines 2, 4, 5, 6, 7, 13, 18, 21, 24)
6. the name of the country asked alone, `honduras`, answers a street named after it (no line of the csv)
