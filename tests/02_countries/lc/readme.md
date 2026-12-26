# saint lucia

35 addresses in 8 of the 10 quarters: public buildings, such as the central police station, the city hall, the
ministry of health, the electoral department, the british high commission, the embassy of france and the national
archives (lines 3 to 9), police stations, hospitals and post offices (lines 17, 18, 20, 28, 29, 33, 35), the national
cricket ground and mindoo phillip park (lines 10, 11), kfc and burger king restaurants (lines 12 to 14), and banks,
shops, schools, a church, a clinic and a street (the other lines). there is no mcdonald's in the map of the country.

every place was checked against a second map, and is the position that map gives to it, or to the street on line 36.
that map also writes the street of every line and the numbers of lines 2, 15, 22 and 27, but the name of the street of
line 11, which is the one of openstreetmap. the name expected is the one of openstreetmap: its street, and the quarter
that holds the place. `Castries-Gros Islet Highway` is `Sir Julian R. Hunte Highway` there (line 21), `Waterfront` is a
part of `John Compton Highway` (line 5) and `W Quinlan St` is `West Quinian Street` (line 28).

the only areas of the map are the ten quarters (level 4), each named as its main town. rodney bay, vigie and the
other places are points, so the main ones are other names of their quarter. canaries and choiseul have no line: no
address with a street was confirmed there.

## known quality problems

the lines are the ones of `geocode-parameters.csv`.

1. a number out of the ones the street has room for answers as the first of them: `1 Bridge Street` answers number 8 (line 2)
2. a street asked without a number answers at its middle, up to 770 m away (lines 5, 6, 8, 10, 18, 31)
3. a house number of three digits is not read, since the second part of a post code, as `LC04 101`, would be taken for one: `336 Bridge Street, Castries` answers the street without a number (no line of the csv)
4. on the map of the whole country, `Castries`, `Soufriere` or `Vieux Fort` alone answers a highway or a roundabout with that name (no line of the csv)
5. a street asked with a place the preset does not name, and without its quarter, can answer `St Louis Street`, as `Poinsettia Rd, Becune Park, St Lucia` (no line of the csv)
