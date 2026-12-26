# bahamas

37 addresses in 9 of the 33 districts: mcdonald's restaurants (lines 2 to 4), the national stadium (line 5), the
embassy of the united states (line 6), public buildings, such as the national art gallery, the public library,
the police headquarters and the central bank (lines 7, 8, 11, 13, 21, 25, 26, 34, 35, 38), and hospitals, banks,
shops, churches and a hotel (the other lines).

every place was checked against a second map, and is the position that map gives to it. it writes the house
numbers of lines 6, 9, 10, 14 to 16, 18 and 23; the ones of lines 17 and 19 to 22 are the ones of openstreetmap,
and the second map gives only the place. the name expected is the one of openstreetmap: its street, and the areas
that hold the place. `Thompson Boulevard` is `University Boulevard` there (line 21).

the bahamas have no states: the district (level 8) is the area under the country, and nassau, freeport and the
other towns are no area of the map, only another name of their district.

## known quality problems

the lines are the ones of `geocode-parameters.csv`.

1. harbour island is drawn inside north eleuthera, so its addresses are answered in both districts (line 33)
2. a long street asked without a number answers at its middle, up to 15 km away on queen's highway (lines 8, 12, 25, 32, 34, 36)
3. a number the map does not hold is placed by estimate, about 2 km away at most (lines 14, 16, 19, 20): most numbers of the country are drawn on buildings, and only the ones drawn as points are read
4. on the map of the whole country, `11 West St, Nassau` and `W Bay St, Cable Beach` answer the part of west bay street in grove west, which the map of the tests does not hold (lines 15, 24)
5. on the map of the whole country, `Nassau` alone answers `Nassau Street`; `Nassau, Bahamas` answers the district (no line of the csv)
