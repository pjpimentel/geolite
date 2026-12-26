# cuba

at least one address of each of the 15 provinces and of the isla de la juventud: the embassies (lines 2 to
17), the baseball stadiums (lines 18, 29, 31 to 33, 37, 39, 41, 44, 45, 48, 50, 53, 58, 60) and the
ministries, hospitals, museums, theatres and hotels (the other lines). cuba has no mcdonald's open to the
public. the addresses are written the way cuba writes them, with the streets of the corners after the
number: `e/ 20 y 22` is between the two, `esq. 7ma` is at the corner. every place was checked against a
second map, and is the position that map gives to it; the place of a stadium is its field, not its gate.
the name expected is the one of openstreetmap: its street, and the areas that hold the place.

## known quality problems

the lines are the ones of `geocode-parameters.csv`.

1. the streets of the corners are searched as part of the name, and one of them, the neighbourhood or another city answers first (lines 2, 3, 5, 8, 9, 13, 14, 15, 17, 19, 20, 21, 25, 27, 28, 30, 35, 47, 49, 52, 54, 55); without them 41 of the 59 lines are right, instead of 29. a preset cannot leave them out of the search: it is planned in `changelog.md`, as the corner words of a country
2. the number of a corner is read as the house number of a street asked without one (lines 22, 36), which the same planned change covers
3. a number that is the name of the street is read as its house number too: `avenida 20` answers number 20 (line 39), `calle 40` and `calle 32` an estimated one (lines 32, 60)
4. vedado is drawn as several neighbourhoods, such as `Rampa` and `Vedado – Malecón`, and a street that crosses them answers in another one (lines 8, 9, 14, 20, 22, 25)
5. one street is drawn under two names, such as `Los Maceo` and `Los Maceo (Providencia)`, or two streets share one, and the other one answers (lines 10, 19, 23, 30, 35, 39, 54)
6. a street without its kind in the map, such as `Capdevila (Cárcel)`, is not found in la habana when it is asked with `calle` (line 17)
7. a number the street has no room for answers as another one (line 11), and one the map does not have is placed by estimate, up to 2 km away (line 6)
8. the street of the address is not among the ones answered for the place, too far from it (lines 18, 21)
9. on the map of the whole country, a street of a provincial capital can answer in a smaller town of the province that has one of the same name: `calle milanes, matanzas` answers in calimete (no line of the csv, whose map holds only the surroundings of its places)
