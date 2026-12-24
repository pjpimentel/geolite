# belize

the addresses are the ones of the embassies (lines 2 to 5, 14), of the offices of the development finance corporation
(lines 6, 17, 19 to 22), of banks and credit unions (lines 7, 8, 10, 13, 16, 18, 23 to 27), and of the tourism board,
the general post office, the museum of belize and the electricity company (lines 9, 11, 12, 15), some of them
shortened. the places are the ones of openstreetmap, checked against a second map, or the ones of that second map where
openstreetmap has none (lines 17, 21, 22). the two agree within 60 m. the bank
of line 23 was not found on the second map.

the geofabrik extract of belize misses the ways 194198510 and 384124908 of its sea border, so the country, belize
district and toledo never close in it. the map of the tests is cut from the extract plus a straight way in place of
each.

## known quality problems

the lines are the ones of `geocode-parameters.csv`.

1. an address given by the crossing of two streets answers the city alone (lines 18, 19)
2. the miles of an address on a highway are read as the house number, and not as the distance from the city (line 15)
3. a number past the last one the length of the street allows answers as that last one (line 22)
4. a street the map holds under two spellings answers the one asked, even when the place is on the other (line 25)
5. a number the map does not hold is placed by the length of the street, far from the place (lines 2, 3, 8, 9, 10, 13, 16, 20)
6. a street asked without a number answers at its middle, far from the place (lines 12, 14, 26, 27)
7. a neighbourhood, such as `king's park`, is not answered, and the street asked with one may not be found (no line of the csv)
8. `philip goldson highway, belize city` answers `Old Philip Goldson Highway` first (no line of the csv)
