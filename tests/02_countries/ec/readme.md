# ecuador

## known quality problems

the lines are the ones of `geocode-parameters.csv`.

1. a number drawn on a building is not read, so its place is estimated (lines 6, 7, 12, 19)
2. a compound number the base does not hold is not estimated, so the street answers without it, far from the place (lines 5, 11, 14)
3. a compound number written with spaces is read only up to the first one (line 17)
4. a probable error in the data of openstreetmap: the number 121 stands between 1126 and 1216, and a second map has the place on another street, so the number answered is the one of the end of the street (line 7)
5. a place deep in a block is answered on its street (lines 9, 13, 21)
