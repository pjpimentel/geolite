# guatemala

the addresses are the ones of the mcdonald's restaurants, as their site writes them, and of public
buildings (lines 4, 10, 11, 28). the places are the ones of openstreetmap, checked against a second map.

## known quality problems

the lines are the ones of `geocode-parameters.csv`.

1. a compound number the map does not hold, such as `10-56`, is not placed between its two crossings: the street answers without it, at its middle, far from the place (lines 2, 3, 5, 6, 7, 9, 12, 15, 16, 17, 18, 19, 20, 23)
2. the two halves of a compound number are searched as words too, so another street or another zone that carries one of them answers first (lines 2, 4, 12, 13, 14)
3. where the zones are not in the map, the number of a zone is searched like the number of a street: a street named after the zone, or another street of the city, answers before the right one (lines 22, 24, 25, 26, 27)
4. a street known by a popular name that is also the name of another one answers as the other (lines 8, 14)
5. `no.` before the number is in no name of the map, so a similar street answers first (line 21)
6. a street name with a number, asked by its popular name, or a zone asked without a house number, is read as the house number too (lines 4, 7, 13, 14, 26)
7. a number drawn on a building is not read, and most numbers of the country are (no line of the csv)
8. the street of the place is not in the map (line 29)
