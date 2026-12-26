# mexico

at least one address of each of the 32 states: the seats of the state governments and other public
buildings, the stadiums (lines 3, 4, 6, 14, 19, 25, 26, 29, 35, 39, 45, 49, 52) and the mcdonald's
restaurants (lines 5, 8, 11, 12, 18, 21, 27, 31, 33, 36, 40, 41, 44, 47, 54). every place was checked
against a second map, and is the position that map gives to it; the place of a stadium is its field, not
its gate. the name expected is the one of openstreetmap: its street, and the areas that hold the place.

## known quality problems

the lines are the ones of `geocode-parameters.csv`.

1. most neighbourhoods (colonias) of the country are not in the map, and a word of the question that no name has makes the answer another street, a city or a state (lines 3, 13, 31, 46, 52)
2. a number of five digits, usual in tijuana and about 0.5% of the numbers of the map, is not read, and the street answers without it, at its middle: the preset reads four digits at most, because with five the post code of an address without a number is read as its house number (lines 4, 5)
3. a number the length of the street has no room for answers as another one (lines 18, 21, 26, 35, 41)
4. one street drawn under two names, such as `Calle Siete Colinas` and `7 Colinas`, answers by the other one, or by a cycle track or a street named alike (lines 2, 22, 25, 34, 42, 54)
5. `poniente`, not in the name of the street in the map, makes another street answer first (line 29)
6. a street name with a number followed by a comma, such as `calle 8,`, or the number of the street that crosses it, such as `x 61`, is read as the house number (lines 7, 53)
7. a street asked without its kind answers as the municipality of that name (line 9)
8. an address of mexico city can answer with `Ciudad de México` twice, once as a city that the map draws inside one borough (line 14)
9. a street that crosses areas answers first in another one, or in none of its neighbourhoods (lines 6, 18, 41, 44, 54)
10. the street of the address is not among the ones answered for the place, too far from it (lines 4, 14, 31)
