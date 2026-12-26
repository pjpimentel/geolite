# trinidad and tobago

60 addresses in the 15 areas of the country, the boroughs, the regions and tobago: seats of the government and of its
cities, embassies and a ministry (lines 2 to 4, 7 to 10, 35, 48), police stations (lines 12, 15 to 17, 19 to 21, 25, 27,
28, 40 to 43, 46), hospitals (lines 29, 36, 45), stadiums (lines 5, 6, 30, 32 to 34, 50), a museum and two libraries
(lines 11, 24, 49), a mcdonald's (line 13), kfc restaurants (lines 14, 18, 22, 23, 26, 31, 37 to 39, 44, 47), and shops,
schools, companies, a building and a street (the other lines).

every place was checked against a second map, which gives the street, the number and the position of each line, or the
position of the street on line 51. the name expected is the one of openstreetmap: its street, and the areas that hold the
place. the two maps name some streets in another way: `S.S. Erin Road` and the `High Street` of siparia are
`San Fernando Siparia Erin Road` (lines 39, 57), `Guapo Main Road` is `Guapo Road` (line 41), `Bhagna Trace` is
`Bagna Trace` (line 54), and `Cemetery Street` is written `Cemetary Street` (line 20). two restaurants, a hospital and a
school were left out, the maps put them on different streets.

the areas of the map are the 14 boroughs, cities and regions and tobago (level 4), and saint james (level 9). the towns
are points, so each one is another name of its region, and of two regions when its addresses are in both: many addresses
of `Port of Spain` are in san juan-laventille. `LP 63` is the number of a light pole, read as the number of the house.

## known quality problems

the lines are the ones of `geocode-parameters.csv`.

1. the numbers of a main road start again in every town, and the towns have no boundary: the number answers in another town of the region, up to 8.3 km away (lines 22, 39, 52)
2. a street asked without a number answers at the middle of one of its parts, up to 11.2 km away (lines 4, 6, 11, 12, 15, 16, 18, 21, 34, 36, 38, 40, 41, 43, 47, 50)
3. a range of numbers, such as `2-4`, is not read as a house number, and the street answers without one (lines 2, 9, 10, 13, 27, 53)
4. a hole of an area is not cut out of it: geolite does not read the `inner` role of the members of a relation. arima is a hole in the region of tunapuna-piarco, so its streets answer with both names, `Arima, Tunapuna-Piarco`, the state twice (lines 25, 26)
5. a number glued to the light pole, as `LP#57`, is not read, and the street answers without one (line 55)
6. a street with two names in the map answers by the one asked, up to 2.8 km away: `Third Avenue` and `3rd Avenue`, `Naparima Mayaro Road` and `High Street: Naparima Mayaro Road`, `Bhagna Trace` and `Bagna Trace` (lines 19, 40, 54)
7. the map does not hold the street of three stadiums, `Balmain Main Road`, `Old Race Course Road` and `Brian Lara Boulevard` (lines 30, 32, 33)
8. on the map of the whole country, `San Fernando`, `Chaguanas` or `Tobago` alone answers a road with that name (no line of the csv)
