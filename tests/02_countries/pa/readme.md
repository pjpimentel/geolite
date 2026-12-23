# panama

## known quality problems

the lines are the ones of `geocode-parameters.csv`.

1. another street that carries the asked name as its own answers before the avenue popularly known by it (lines 2, 11)
2. the number of a street with a comma after it, such as `calle 13,`, is read as the house number too (lines 19, 20)
3. a street that crosses areas answers first in another one, or in none of its neighbourhoods (lines 10, 13, 19, 23, 24, 25)
4. a street of san miguelito answers with `Distrito de Panamá` too, the district beside it (line 17)
5. a number drawn on a building is not read, so its place is estimated (lines 28, 29)
6. a street asked without a number answers at its middle, far from the place (lines 3, 5, 6, 9, 12, 14, 15, 16, 18, 21, 22, 26, 27)
7. a number inside the popular name of a street is read as its house number too: `calle 53 este bella vista panama` answers `Calle Jose de la Cruz Herrera, 53` (no line of the csv)
