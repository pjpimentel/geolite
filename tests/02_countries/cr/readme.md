# costa rica

## known quality problems

the lines are the ones of `geocode-parameters.csv`.

1. the number of a street with a comma after it, such as `avenida 4,`, is read as the house number too (lines 3, 10, 11, 13, 14, 15, 16, 17, 21)
2. a street whose name is only the number asked answers before the one that also carries the name of a person, such as `Avenida 2 Libertador Juan Rafael Mora Porras` (lines 3, 4, 5, 6, 10, 17)
3. a ramp named after the street answers before the street (line 11)
4. the house number counts the metres from the last corner and starts again at every block, so its place on the whole street is wrong (lines 4, 5, 6, 7, 8, 9)
5. a number drawn on a building is not read, and almost every number of the country is (lines 4, 5, 6, 7, 8, 9)
6. a street that crosses districts answers first in another one (lines 7, 14)
7. a street asked without a number answers at its middle, far from the place (lines 2, 12, 13, 15, 16, 18, 19, 20, 21, 22)
