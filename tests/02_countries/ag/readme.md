# antigua and barbuda

34 addresses in the six parishes and barbuda: the stadiums, the antigua recreation ground, the sir vivian richards
stadium and the coolidge cricket ground (lines 2 to 4), public buildings, such as the police stations, the museum, the
general post office, the labour department, the treasury, the development bank, the high court, the passport office, the
sir lester bird medical centre and the embassies of china and venezuela (lines 5 to 15, 27 to 29), kfc and subway
restaurants (lines 16 to 20), and a church, a university, a school, shops, restaurants, a guest house and a street (the
other lines). there is no mcdonald's in the country.

every place was checked against a second map, and is the position that map gives to it, or to the street on line 33.
the name expected is the one of openstreetmap: its street, and the parish that holds the place. where the two differ:

- line 3: `Sir Sydney Walling Highway` is `Sir Sidney Walling Highway` in openstreetmap
- line 4: that map writes no street, `1 Pavilion Drive` is the address of openstreetmap
- line 17: `Buckley Line` is `Buckleys Road`
- line 21: that map writes number 55, openstreetmap has number 5 on the same building
- lines 28 and 29: that map writes no street beside the police stations, but has both streets, at the place asked
- line 30: `Pares Village Main Rd` is a part of `Sir Robin Yearwood Highway`

the parishes and barbuda are the areas of the answer (level 6). level 4 is left out, since it repeats barbuda and
redonda. every town and village is a point, so the main ones are other names of their parish. numbers are rare: the
map of the country has about 25 of them with a street.

## known quality problems

the lines are the ones of `geocode-parameters.csv`.

1. every answer writes the country twice, as `Antigua and Barbuda (land mass), Antigua and Barbuda`: openstreetmap has a second relation of level 2, 9604462, tagged `boundary=land_area`, and no attribute of a preset leaves a relation out. it is the `wrong_area` of every line, whose parish is right in all of them
2. a street asked without a number answers at its middle, up to 2.3 km away (lines 2, 19, 23, 28, 31 to 33)
3. two streets of one parish with the same name are not told apart: `High Street, St. John's` answers the one 1.8 km east of the centre (line 7)
4. a number the map does not hold is placed by estimate, up to 610 m away (lines 18, 21, 34)
5. a place is far from its street in the map: independence avenue ends before the church, so its coordinates answer other streets (line 21), and river road and the highway of the stadium are 420 m and 350 m away (lines 3, 35)
6. a town or a parish asked alone can answer a street with that name, as `St. John's`, `English Harbour`, `Parham` or `St. George` (no line of the csv)
7. a street with a common word loses to one named as a saint: `Bay St, St John's` answers `St. John's Street` and `James St, Barbuda` answers `St James Drive` (no line of the csv)
8. montserrat has no boundary, so its rows are in the base of antigua and barbuda and follow its preset (no line of the csv)
