# brazil

## known quality problems

the lines are the ones of `geocode-parameters.csv`.

1. a number drawn on a building is not read, so its place is estimated (lines 12, 14, 16, 21, 24, 29, 93, 102, 105, 106)
2. a number that openstreetmap does not hold is estimated too (lines 90, 104, 138)
3. a street with two numberings is estimated on the wrong one, kilometres away (lines 12, 16)
4. a large place, or a road with no number, is answered far from its point (lines 10, 11, 14, 21, 115, 116)
5. a stretch of the street without the number answers before the one that holds it (lines 17, 131, 148, 152, 158)
6. a street in two neighbourhoods answers the wrong one first (line 142)
7. a name that openstreetmap spells another way is not found (lines 91, 92, 94, 99, 133)
8. an abbreviation out of the preset is not understood (line 134)
9. `s/n` in the query can hide the street (line 124)
10. with no street type in the query, another type answers first (line 123)
11. a street named after the city asked answers before the right one (lines 141, 149)
12. a square drawn as a park is not read (line 76)
13. a city whose limit is not whole in the map is missing from its streets (line 117)
14. the city of vitória is not tied to its state, so its streets answer twice (line 140)
15. a point deep in a block does not find its street, as ten others are nearer (lines 12, 105)
