# bolivia

## known quality problems

the lines are the ones of `geocode-parameters.csv`.

1. a number whose street is written without the accent on its node is not tied to the street that has it, so its place is estimated (line 10)
2. a street drawn in pieces answers first one that does not hold the place (lines 18, 20)
3. a place deep in a block is answered on its street (line 6)
4. two places of the street have the same number, and the other one answers (line 4)
