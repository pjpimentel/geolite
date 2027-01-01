# colombia

## known quality problems

the lines are the ones of `geocode-parameters.csv`.

1. a number drawn on a building is not read, so it is missing from the answer (lines 13, 14, 15, 19)
2. a stretch of the street without the number answers before the one that holds it (lines 17, 20)
3. a number that openstreetmap writes with a space, such as `7 81`, is not found by `7-81` (line 5)
4. a large place is answered far from its point (lines 12, 16)
