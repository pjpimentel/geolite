# peru

## known quality problems

the lines are the ones of `geocode-parameters.csv`.

1. a number drawn on a building is not read, so its place is estimated (lines 4, 5, 7, 13, 15, 19, 20)
2. a number whose street is written without the accent on its node is not tied to the street that has it, so its place is estimated (line 2)
3. a stretch of the street that openstreetmap writes another way answers before the one that holds the place (lines 11, 12, 15, 20)
4. a street named after a city loses to the street of that city named after the one asked, `avenida arequipa, lima` answers avenida lima in arequipa (line 4)
5. a place deep in a block is answered on its street (lines 14, 21)
