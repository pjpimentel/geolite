# chile

## known quality problems

the lines are the ones of `geocode-parameters.csv`.

1. a number drawn on a building is not read, so its place is estimated (lines 8, 16)
2. the city of valparaíso holds islands 800 km away, so it is not tied to its region and its streets answer under the city or the region, never both (lines 8, 14, 20)
3. a place deep in a block is answered on its street (lines 7, 15, 17, 18)
4. a street drawn in two pieces answers first the one without numbers (line 2)
5. a passage written without the accent, as in the query, answers before the street that has it (line 13)
