# el salvador

the addresses are the ones of the mcdonald's restaurants (lines 2 to 7, 9, 11 to 14, 17, 18, 20, 29), of the
offices of the national registry (lines 10, 16, 21, 23 to 26, 31), of the public hospitals (lines 8, 15, 19, 27,
28, 32) and of two town halls (lines 22, 30), some of them shortened. the places are the ones of openstreetmap,
checked against a second map, or the ones of that second map where openstreetmap has none (lines 22 to 25, 28, 30). the
two agree within 70 m, but for the hospital of santa ana, 170 m apart (line 19), and the old hospital of la union,
which the second map has only as a street (line 32).

## known quality problems

the lines are the ones of `geocode-parameters.csv`.

1. an address given by the crossing of two streets answers the other street, or one that mixes the two names (lines 5, 7, 8, 10, 21, 30)
2. the name of a barrio is in no area of the map, so a street that carries one of its words, or the city alone, answers first (lines 24, 26, 31)
3. a compound number the map does not hold, such as `1-8`, is not placed: the street answers without it, at its middle (lines 15, 16, 21)
4. an ordinal or a kilometre is read as the house number (lines 9, 19)
5. a number past the last one the length of the street allows answers as that last one (line 13)
6. a street with a similar name answers before the right one (lines 11, 15, 29)
7. a street asked without a number answers at its middle, far from the place (lines 2, 3, 6, 12, 14, 17, 20, 28)
8. the name of the country asked alone, `el salvador`, answers a street named after it (no line of the csv)
