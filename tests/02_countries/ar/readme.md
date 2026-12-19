# argentina

## known quality problems

the lines are the ones of `geocode-parameters.csv`.

1. a number drawn on a building is not read, so its place is estimated (lines 2, 3, 5, 8, 9, 10, 17, 18, 20)
2. a city drawn only at level 7 is not read by the preset, so it is missing from the answer (lines 11, 13, 19); asked by name, the street of another city can answer, 524 km away in line 11
3. the city of buenos aires is tied to one of its comunas, so its streets answer under comuna 4 first (lines 14, 17, 18)
4. a place deep in a block is answered on its street (lines 13, 16)
5. a number that openstreetmap writes on a place blocks away answers before the right stretch of the street (line 19)
