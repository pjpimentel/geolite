# barbados

52 addresses in the 11 parishes: public buildings, such as the central bank, the supreme court, the residence of the
prime minister, the british high commission, the embassy of venezuela, the ministry of education, the licensing and
water authorities, the national library and a police station (lines 3 to 6, 8 to 13), hospitals, clinics and
international organisations (lines 7, 14 to 18), kensington oval, the 3ws oval, a cricket club and the turf club
(lines 19 to 22), kfc and chefette restaurants (lines 23 to 28), and banks, shops, schools, churches, hotels, museums
and streets (the other lines). mcdonald's left the country in the nineties.

every place was checked against a second map, and is the position that map gives to it, often the building and not
its door on the street, or to the street on lines 30 to 32, 45 and 52. that map also writes the street of every line, but
line 46, where it writes only `Nesfield`: the street there is the one of openstreetmap, which that map names nearby.

the name expected is the one of openstreetmap: its street, and the areas that hold the place. a place out of every
neighbourhood takes the one of its street only when the whole street is in it (line 8). some streets have another name
there: `Hastings Road` is a part of highway 7 (line 26), `Mighty Grynner Highway` is the spring garden highway
(line 39), `Collymore Rock Road` is upper collymore rock (line 25), `Richmond Hill` is richmond road (line 49) and
`Foursquare Factory Road` is foursquare road (line 53).

the areas are the parishes (level 6), bridgetown and holetown (level 8), and the neighbourhoods (levels 9 and 10).
speightstown, oistins, hastings and most villages are points, so they are other names of their parish.

the second map puts four more places on streets that openstreetmap does not have there, and they were left out: golf
view terrace, kingsland main road, colleton road and cherry tree hill.

## known quality problems

the lines are the ones of `geocode-parameters.csv`.

1. the number of a highway with a comma after it, or of a highway the map names another way, is read as a house number: `Highway 2, St. Thomas` answers number 2 (lines 26, 41, 46, 47, 48, 50)
2. a street that crosses neighbourhoods, or the limit of bridgetown, answers in another part of it (lines 28, 36, 37, 38, 39, 47, 48)
3. a street asked without a number answers at its middle, up to 730 m away, and a highway up to 5.4 km away (lines 2, 15, 16, 20, 39, 43, 46, 47, 48, 50)
4. fusilier road is drawn in two pieces, one of them written `Fusiller Road`, and the other one answers (line 51)
5. the turf club is on bush hill for the second map, and nearer to garrison road in openstreetmap: its coordinates do not answer bush hill (line 22)
6. a post code the preset does not list, together with a parish, can answer a street named as a parish, such as `St. George Street` (no line of the csv)
7. a parish asked alone can answer a street with its name, as `Christ Church` answers `Church Road` (no line of the csv)
