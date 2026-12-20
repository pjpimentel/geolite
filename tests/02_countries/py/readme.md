# paraguay

## known quality problems

the lines are the ones of `geocode-parameters.csv`.

1. a number drawn on a building is not read, so its place is estimated (lines 2, 8, 9, 12, 21)
2. a city whose boundary is drawn twice, the town inside its district, is written twice in the answer (lines 3, 19)
3. two places of the street have the same number, and the other one answers (line 3)
4. a street asked without a number answers the middle of it, or of one of its pieces, far from the place (lines 10, 11, 13, 14, 16)
5. a village with no boundary is not known by its name, so a place of another city answers (line 15)
6. a place deep in a block is answered on its street (lines 7, 17)
