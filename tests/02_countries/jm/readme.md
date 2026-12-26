# jamaica

58 addresses in the 14 parishes: seats of the government, courts and municipal corporations (lines 2, 5 to 8, 12,
18, 21, 31, 35, 38, 41, 42, 44, 47 to 50, 54, 58), embassies (lines 14, 16, 17), the national stadium and sabina park
(lines 23, 24), kfc and burger king restaurants (lines 26 to 30, 32, 33, 36, 37, 40, 43, 45, 51, 52, 56), and
hospitals, museums, hotels and other public places (the other lines). mcdonald's left the country in 2005.

every place was checked against a second map, and is the position that map gives to it, often the building and not
its door on the street. the name expected is the one of openstreetmap: its street, and the areas that hold the place
when the street enters them. the postal district of kingston is written the way the country writes it, `Kingston 10`.

most of the towns, kingston, montego bay and mandeville among them, have no boundary in openstreetmap: the parish is
the area of the answer, and the town is another name of its parish. the counties are left out, no address has them.

## known quality problems

the lines are the ones of `geocode-parameters.csv`.

1. an address without a house number takes the postal district as one: `Kingston 6` answers number 6 (line 23)
2. a number out of the ones the street has room for answers as the first or the last of them, up to 2.3 km away (lines 8, 18, 28, 29, 35)
3. a range of numbers, such as `10-16`, is not read as a house number, and the street answers without one (lines 9, 10)
4. a street that crosses neighbourhoods answers in another one when the address does not name it, up to 2.3 km away (lines 14, 15, 27, 42)
5. a number the map does not hold is placed by estimate, up to 2.4 km away (lines 2, 22, 36, 43, 54, 55, 57)
6. a street asked without a number answers at its middle, up to 1.6 km away (lines 13, 32, 34, 39, 52, 53)
7. a street of the place is far from it in the map, and the coordinates answer other streets (lines 15, 48)
8. two towns of one parish with a street of the same name are not told apart: `main street, bog walk` can answer another town of saint catherine (no line of the csv)
9. negril is a name of westmoreland alone, and its streets in hanover are found by `hanover` (no line of the csv)
