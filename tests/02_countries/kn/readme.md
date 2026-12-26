# saint kitts and nevis

38 addresses in 12 of the 14 parishes, on both islands: public buildings, such as the government headquarters, the
judicial complex, the post office, the national museum, the embassies of taiwan and brazil and the central bank
(lines 2 to 9), the football and the cricket stadiums of warner park and elquemedo willett park (lines 10, 11, 33),
kfc and burger king restaurants (lines 12 to 14), police stations (lines 3, 22, 26 to 28, 39), the alexandra hospital
(line 30), the two airports (lines 20, 36), and a bank, schools, hotels, museums, a library, a fortress and shops (the
other lines). there is no mcdonald's in the map of the country.

every place was checked against a second map, and is the position that map gives to it. it also writes the street of
lines 2 to 8, 10 to 12, 14, 15, 17, 19, 25, 28 to 31, and the number of line 16. on the other lines it gives only the
place and its town, and the street is the one of openstreetmap beside it. the name expected is the one of
openstreetmap: its street, and the parish that holds the place. `E Independence St` is `East Independence Square Street`
there (line 4), `Taylor's Range` is `Taylors Road` (line 7) and `Hosford Rd` is `Horsfords Road` (line 8).
the second map writes `Island Main Road` for the fortress, 570 m away from it: line 23 has the road that leads there.

left out, since the two maps do not agree: the marriott hotel, `858 Frigate Bay Road` in the second map and beside
`Zenway Boulevard` in openstreetmap, and the number `586` that map gives to two places of `Fort Street` (line 15).

the areas are the two islands (level 4) and the 14 parishes (level 6). basseterre, charlestown, sandy point and the
other towns and villages are points, so the main ones are other names of their parish.

## known quality problems

the lines are the ones of `geocode-parameters.csv`.

1. the number of a post office box is read as a house number: `P.O. Box 119` answers `Taylors Road, 119` (line 7)
2. a street asked without a number answers at its middle, up to 4.6 km away on the road around the island (lines 21, 22) and 800 m on the others (lines 9, 19, 27, 33, 37)
3. house numbers are almost never written, and the map has only four: any other number is placed by the length of the street
4. on the map of the whole country, a building asked with `Saint Kitts and Nevis` in full can answer the country, as `Treasury Building, Bay Rd` (line 6)
5. on the map of the whole country, a street asked with a place that names another street can answer that one: `Prospect Road, Church Ground` answers `Church Ground Road` (line 37)
6. `St. Kitts & Nevis` alone answers the island, and `Cayon, St. Kitts` answers `Cayon Street` of basseterre (no line of the csv)
