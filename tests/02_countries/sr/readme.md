# suriname

## known quality problems

the lines are the ones of `geocode-parameters.csv`.

1. a number drawn on a building is not read, so its place is estimated (lines 4, 9, 14, 19)
2. a compound number the base does not hold is not estimated, so the street answers without it, far from the place (lines 3, 12)
3. a street drawn in pieces answers first one that does not hold the place (line 18)
4. a street asked without a number answers the middle of it, far from the place (line 16)
5. a place deep in a block is answered on its street (lines 6, 7)
