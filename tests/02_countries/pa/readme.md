# panama

the addresses are the ones of the mcdonald's restaurants (lines 2 to 27), of international offices (lines
28, 29 and 33 to 36), of public buildings (lines 30 to 32 and 37 to 42) and of the stadiums (lines 43 to
47). the places were checked against a second map.

## known quality problems

the lines are the ones of `geocode-parameters.csv`.

1. another street that carries the asked name as its own answers before the avenue popularly known by it (lines 2, 11)
2. the number of a street with a comma after it, such as `calle 13,`, is read as the house number too (lines 19, 20)
3. a street that crosses areas answers first in another one, or in none of its neighbourhoods (lines 10, 13, 19, 23, 24, 25, 33, 41, 42)
4. a street of san miguelito answers with `Distrito de Panamá` too, the district beside it (line 17)
5. a number drawn on a building is not read, so its place is estimated (lines 28, 29)
6. a street asked without a number answers at its middle, far from the place (lines 3, 5, 6, 9, 12, 14, 15, 16, 18, 21, 22, 26, 27, 38, 39, 41, 42)
7. a number inside the popular name of a street is read as its house number too: `calle 53 este bella vista panama` answers `Calle Jose de la Cruz Herrera, 53` (line 33)
8. two streets that cross are not placed at their crossing: the first one answers at its middle, with the number of the other as its house number (lines 31, 32, 34, 35, 37), the other one answers (line 36), or only the city or the country does (lines 30, 40)
