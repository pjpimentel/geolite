# nicaragua

an address of nicaragua is told from a landmark (`de la rotonda, 2 c. al sur`), so almost no official one names a
street. the addresses are the street of a known place: the mcdonald's restaurants (lines 2 to 7, 12, 14, 15), the
hospitals (lines 8 to 10, 13, 18, 22, 23, 26, 27), the town halls (lines 11, 19, 21, 24, 29, 30, 32), the stadiums
(lines 16, 31), the courts (lines 17, 20), a bank (line 28) and an office (line 25). the places are the ones of
openstreetmap, checked against a second map, or the ones of that second map (lines 10, 21). the two agree within 110 m,
but for the hospital of leon, 180 m apart (line 13), and the town hall of granada, which the second map has 1.1 km
away, on the same street (line 24).

the neighbourhood of an expected name is the one that holds the reference point in openstreetmap. most towns are drawn
as a neighbourhood too, so the name and the post code of the town come twice (line 12).

## known quality problems

the lines are the ones of `geocode-parameters.csv`.

1. a street of managua with a quadrant (`S.E.`) answers as the one of the same number in tipitapa (`SE`), which is in the department of managua too (line 8)
2. a kilometre with a decimal, such as `km 7.5`, is searched as two numbers, and a street of another city answers (line 6)
3. a whole kilometre is read as the house number, and the road answers in another city it crosses (line 3)
4. the same avenue is written `18a Avenida SO` and `18a Avenida S.O.` in the map, and an ordinal without its letter is read as the house number too (lines 8, 10)
5. a long street asked without its neighbourhood answers in another one it crosses, up to 1.1 km from the place (lines 2, 7, 9, 15)
6. a landmark in the address, such as `metrocentro`, takes the answer to the neighbourhood that has its name, next to the one of the place (line 4)
7. a street asked without a number answers at its middle, far from the place (lines 12, 13, 20, 21, 22, 23, 24)
8. the map gives the town of jinotepe the post code of masaya, 41000, next to its own (line 27)
9. an address told from a landmark, such as `de la rotonda el gueguense, 2 c. al sur`, is not placed (no line of the csv)
