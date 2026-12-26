# canada

at least three addresses of each of the 10 provinces and 3 territories: the legislatures, the federal
parliament (line 14) and the city halls of montréal and iqaluit (lines 21, 46); the stadiums, arenas and
sports centres (lines 3, 6, 9, 12, 15, 19, 22, 23, 26, 28, 31, 34, 37, 40, 43, 47); and the mcdonald's
restaurants (lines 4, 7, 10, 13, 16, 17, 20, 24, 25, 29, 32, 35, 38, 41, 44). nunavut has no mcdonald's.
the addresses of quebec are written in french, the other ones in english. every place was checked against
a second map, and is the position that map gives to it. the name expected is the one of openstreetmap: its
street, and the areas that hold the place, without the regions and the counties of level 5.

## known quality problems

the lines are the ones of `geocode-parameters.csv`.

1. a post code such as `E3B 1C5` is two words that no name has, and unlike a number they are not optional in the search: with it, a city, a cycle track or an indoor walkway can answer before the street. asked without the post code, 43 of the 44 addresses answer the right street instead of 37 (lines 13, 17, 27, 28, 30, 33). the preset cannot solve it: the search has to read the post code of the country and make its words optional, as it does with a number
2. a neighbourhood that carries the name of the street, `Broadway–Assiniboine`, answers before `Broadway`, with or without the post code (line 11)
3. a number the length of the street has no room for answers as another one (lines 6, 7, 8, 15, 35, 44)
4. a street that crosses areas answers first in another one, or in none of its neighbourhoods (lines 5, 7, 10, 15, 36, 37)
5. the map holds few numbers, so a place is estimated by the length of its street, more than 500 m away (lines 14, 36, 47)
6. the street of the address is not among the ones answered for the place, a large building nearer to other streets (line 31)
7. the legislatures of the northwest territories and of nunavut are on streets the map does not draw near them (lines 42, 45)
8. new brunswick and nunavut write their names in two languages, `Rue Queen Street` and `ᒥᕝᕕᒃ Mivvik Street`, and the answer has both (lines 27, 28, 29, 46, 47)
