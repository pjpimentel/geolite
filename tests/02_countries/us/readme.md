# united states

three addresses of each state and three of the district of columbia: the state capitol, or another public
building where the capitol has no address of its own on the map (new york, line 101) or no named street
(ohio, line 104, an arena); a stadium, an arena or a racecourse, or the city hall (rhode island, line 117);
and a mcdonald's restaurant, the third line of each state. the addresses of the restaurants are the ones of
openstreetmap. every place is the position a second map gives to the address; for some of them only the
position was read, not the address the second map writes. the name expected is the one of openstreetmap:
its street, and the areas that hold the place.

the geofabrik extract of the united states misses the way 1232724301 of the sea border with canada, about
150 m long, so neither the country nor alaska closes in it. the map of the tests is cut from the extract
plus a straight way in place of it, and without the members of relations the extract does not hold.

## known quality problems

the lines are the ones of `geocode-parameters.csv`.

1. a street asked with a direction its name does not have on the map, such as `s state street` for `State Street`, is not found: the city or a street of another state answers (lines 131, 132, 133)
2. a street on the border of two states is held by one of them, and is not found when asked in the city of the other (line 73)
3. another street that carries all the words asked answers first, such as `East State Street` before `State Street`, or a cycle track named after the street (lines 29, 137)
4. a street that crosses areas or cities answers first in another one, or in none of its neighbourhoods (lines 40, 42, 52, 53, 60, 64, 66, 69, 70, 71, 84, 107, 111, 114, 130, 143, 144)
5. the state is missing from the label of an address of honolulu (lines 32, 34)
6. the numbers of a street seldom start at its beginning, so a number the length of the street has no room for answers as another one (lines 5, 11, 28, 39, 56, 59, 62, 65, 66, 70, 86, 99, 105, 107, 130, 141, 143, 152)
7. a number the map does not hold is placed by the length of the street, more than 1 km from the place (lines 10, 53, 56, 75, 86, 107, 122, 129, 136)
8. the street of the address is not among the ones answered for the place, a large building nearer to other streets (lines 14, 56, 60, 80, 83, 114, 128, 131)
