# saint vincent and the grenadines

42 addresses in the six parishes: public buildings, such as the income tax office, the inland revenue, the electoral
office, the customs and four police stations (lines 3 to 10), arnos vale stadium, the sir vincent beache stadium and
victoria park (lines 11 to 13), a kfc (line 2), and banks, shops, schools, restaurants, a pharmacy, a park and
holiday apartments (the other lines). there is no mcdonald's in the map of the country.

every place was checked against a second map, and is the position that map gives to it. that map also writes the street
of every line and the numbers of lines 14 to 18, except here:

- the three stadiums have no street there, or another one: `Stadium Road` and `Athletic Stadium Road` are the ones of
  openstreetmap, and `Victoria Park Road` is a street of both maps, next to the park (lines 11 to 13)
- the number and the street of line 19 are the ones of openstreetmap, the only house number it has in the country
- it writes `Bay Street` for the customs, and `Upper Bay Street` for a shop of the same street (line 6)

the name expected is the one of openstreetmap: its street, and the parish that holds the place. some streets have
another name there: the `Bay Street` of lines 2 and 5 is `Upper Bay Street`, `Hillsboro Street` is `Hillsboro East`
(line 18), the leeward highway is `Nelson Mandela Highway` from kingstown to layou (line 34), and the `Belmont Road` of
port elizabeth is `Front Street` (line 37).

the only areas of the map are the six parishes (level 6). kingstown, the other towns and the islands of the grenadines
have no boundary, so each one is another name of its parish, and so are the post codes that were seen in use.

## known quality problems

the lines are the ones of `geocode-parameters.csv`.

1. the islands of the grenadines are one parish: a street name that two islands have answers on either, whatever the island asked, up to 50 km away. `Back Street, Port Elizabeth, Bequia` answers the one of union island (line 39), and `Front Street, Clifton, Union Island` the one of bequia (no line of the csv)
2. `Bay Street` is the whole waterfront of kingstown for who writes it, and a short street between `Upper Bay Street` and `Lower Bay Street` in the map, which answers (line 2)
3. a corner answers one of its two streets, not always the first (line 5)
4. a street asked without a number answers at its middle, up to 1.3 km away, and a highway up to 4.9 km away (lines 7 to 12, 20, 23 to 25, 30 to 38, 40 to 43)
5. the numbers of kingstown count the lots and not the metres, and the map has one of them: a number answers up to 100 m from its place (lines 14 to 18)
6. a post box is read as a house number: `P.O. Box 878, Halifax St, Kingstown` answers a number of the street (no line of the csv)

## possible improvements

none of them fits in the preset, each one is a change of geolite itself.

1. read the outlines tagged `place=island` as areas of an address, so the island asked decides between two streets with one name: it answers problem 1. most of the islands, as bequia, canouan and union island, are in the map with that tag
2. leave the number of a post box (`P.O. Box 878`) out of the house numbers of a query: it answers problem 6
