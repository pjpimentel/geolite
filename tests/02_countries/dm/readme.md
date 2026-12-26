# dominica

42 addresses in 7 of the 10 parishes: the windsor park stadium (line 2), public buildings, such as the general post
office, the police headquarters, the government headquarters, the house of assembly and the inland revenue division
(lines 3 to 10), police stations (lines 36, 41), a kfc restaurant (line 11), banks (lines 12 to 15, 18, 22, 23, 27, 28, 30,
33), schools, churches, restaurants and shops, and streets (lines 34, 35, 43). there is no mcdonald's in the country.

every place was checked against a second map, and is the position that map gives to it, or to the street on lines 34, 35
and 43. that map also writes the street and the number of every line. the name expected is the one of openstreetmap:
`Great Marlborough Street` is `Great Malborough Street` there (line 10), `Dr Nicholas Liverpool Hwy` is
`President Doctor Nicholas Liverpool Highway` (line 41), `Edward Oliver Leblanc Hwy` is `Edward Olivier Leblanc Highway`
(line 32) and `Grand Bay Main Rd` is `Grand Bay Road` (line 43). the 1st and the 4th street of canefield have other names
there, and were left out.

the areas of the map are the ten parishes (level 4), roseau (level 6) and a few neighbourhoods (level 10), most of them of
portsmouth. every other town and village is a point, so it is another name of its parish. saint david, saint luke and
saint peter have no line: the second map writes no street for the places found there.

## known quality problems

the lines are the ones of `geocode-parameters.csv`.

1. a street that crosses two neighbourhoods can answer the one next to the place (lines 33, 37)
2. a street asked without a number answers at a point of its own, up to 2 km away on a highway (lines 3 to 6, 11, 32, 35, 36, 40 to 42)
3. few house numbers are in the map, so most are placed by the distance from one end of the street: when the numbers start at the other end, the answer is up to 430 m away (lines 2, 12, 13, 18, 27)
4. on the map of the whole country a street with several parts can answer another part: `2nd St, Canefield` answers the one of river estate, `Imperial Rd, Canefield` a point 3.6 km away (lines 33, 34)
5. a town named alone can answer the road named after it, as `Grand Bay`, `Soufriere` or `La Plaine` (no line of the csv)
6. guadeloupe has no boundary, so the streets of its south, as `Rue de la Poste`, are in the base of dominica when the extract holds both (no line of the csv)
