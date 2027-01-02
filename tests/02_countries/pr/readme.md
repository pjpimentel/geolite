# puerto rico

56 addresses in 23 of the 78 municipalities: public buildings, such as the seats of the government, the
city halls and the courts (lines 2 to 6, 8, 20, 23, 27, 28, 31, 34, 36, 40 to 46), stadiums and an arena
(lines 15, 16, 22, 24, 32, 35), mcdonald's restaurants (lines 47 to 57) and hospitals, museums, hotels,
shopping centres and universities (the other lines, and a street of a housing estate in line 14). the
addresses are written the way puerto rico writes them: `PR` and the post code at the end, `Ave.` and
`Carr.`, a road by its number (`PR-3`, `Carr. 908 Km 1.2`).

every place was checked against a second map, and is the position that map gives to it. the name expected is
the one of openstreetmap: its street, and the areas that hold the place, or the ones of the street in front
of it when the street does not enter them.

the map is cut from the extract of central america: in the one of puerto rico alone the boundary of the
united states does not close, and the answers have no country. the members of relations the extract does not
hold were taken out before the cut.

## known quality problems

the lines are the ones of `geocode-parameters.csv`.

1. a street that crosses neighbourhoods answers in another one when the address does not name it (lines 10, 13, 16, 17, 21, 22, 23, 26, 39, 45, 48, 50, 56), up to 5.8 km away on a long avenue (line 26)
2. a number the street has no room for answers as another one (lines 11, 12, 46): the map gives almost every number of the island to a building, and only the ones drawn as points are read
3. a kilometre is not read: `Km 1.2` is searched as words, and another road answers (line 38)
4. a road asked as `Carr. 172` is not found when its street has a name without `carretera` and the address has a house number too (line 55)
5. two streets share the name or the road number, and the other one answers (lines 49, 57)
6. a number that is the name of the street is read as its house number too: `Calle 5,` answers number 5 (line 14)
7. a number the map does not have, or a long road asked without one, is placed by estimate, up to 2.3 km away (lines 5, 30, 53)
8. a house number of a block, such as `B-19`, is not read, and the name of a municipality alone, such as `ponce`, can answer a street of that name (no line of the csv)
9. an avenue that goes on as an expressway of its name folds into it, and the street takes the kind of the longer one: the `Avenida Luis Muñoz Rivera` of san juan is read as `Expreso Luis Muñoz Rivera`, and asked as `Ave.` a street of that name in guánica answers, 103 km away (line 9); telling the two apart was tried and put off, since it changes the answer of no other line for the better
