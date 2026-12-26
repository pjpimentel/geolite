# venezuela

## known quality problems

the lines are the ones of `geocode-parameters.csv`.

1. a number drawn on a building is not read, so its place is estimated (lines 2, 7, 8, 12, 17, 18)
2. a compound number written with spaces is read only up to the first one (line 5)
3. a street drawn in pieces answers first one that does not hold the place (lines 6, 12, 14)
4. the number in the name of a street is also taken for a house number (lines 11, 15)
5. caracas crosses five municipalities, and its streets are answered under the wrong ones (line 3)
6. a street asked without a number answers the middle of it, or of one of its pieces, far from the place (lines 9, 10, 13, 14, 16)
7. a place deep in a block is answered on its street (line 20)
8. a probable error in the data of openstreetmap: 29 is the street that crosses the avenue, and not the number of the place (line 2)
9. a probable error in the data of openstreetmap: the full address written on the place, and a second map, have it on avenida universidad (line 17)
