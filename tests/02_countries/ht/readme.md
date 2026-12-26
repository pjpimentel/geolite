# haiti

45 addresses in seven of the ten departments: the embassies of france, canada, the united states, brazil,
mexico, switzerland, cuba, spain and japan (lines 2 to 10), ministries, the tax office, the central bank, the
police of delmas 33 and the rectorate of the state university (lines 11 to 19), town halls (lines 20 to 22),
the stade sylvio cator and the land des gabions (lines 23 to 25), epi d'or and muncheez (lines 26 to 28), since
haiti has no mcdonald's, and universities, hotels, museums, hospitals and banks (lines 29 to 46). line 24 is
line 23 written in haitian creole.

every place was checked against a second map, and is the position that map gives to it, often the building and
not its door on the street. the name expected is the one of openstreetmap: its street, and the commune and the
department that hold the place. that map shows most places with no number:

- the number of line 12 is the one the ministry of commerce gives to the wipo, that map confirms only the street
- `Tabarre 41` (line 4) is written by the embassy, not by that map
- `Juvénat 7` (line 34) is the street of openstreetmap where that map places the hotel, with no address there
- the number of the embassy of switzerland and of muncheez was left out (lines 7, 28)
- left out, since that map puts them far from the street it writes: the town halls of delmas and of ouanaminthe,
  the epi d'or of rue clerveaux and the hotel el rancho

the areas of an answer are the department and the commune. the arrondissements and the sections communales are
in the map, but no address found here writes them; the neighbourhoods, such as `Turgeau` or `Péguy-Ville`,
are points in the map: they find the commune that holds them, and are not written in the answer. delmas,
tabarre, cité soleil and pétion-ville are found as `Port-au-Prince` too, the way the second map writes them.

the map comes from the `haiti-and-domrep` extract of geofabrik. the relation of the country (307829) has a
member outside of it, the way 296777074, to be taken out of the relation before the fixture is built.

## known quality problems

the lines are the ones of `geocode-parameters.csv`.

1. the number in the name of a street is read as a house number when a comma follows it, since the comma is
   not taken out before `33,` is compared with the name: `Delmas 33, Delmas` answers `Delmas 33, 33` (lines 14,
   18, 27, 34), and `Delmas 33, #12` answers number 33 instead of 12 (no line of the csv). it is outside the
   preset, in `src/house_number/token.rs`
2. the number of a second street in the address is read as a house number: `Delmas 71 et 75`, `Delmas 56`
   (lines 3, 26)
3. route de delmas has two spellings in the map, `Route de Delmas` and `Route De Delmas`, and the second one
   answers first (lines 3, 26)
4. the boulevard du 15 octobre is `Boulevard du 13 Octobre (Route de Tabarre)` in the map: it is found, but
   `15` is read as a house number (lines 4, 20)
5. at a corner the other street can answer (lines 10, 33), and `rue du quai` answers in les cayes (line 17); on
   the map of the whole country it answers in port-au-prince. it is planned in `changelog.md`, as the corner
   words of a country
6. avenue jean-paul ii has three names in the map, and `turgeau` finds the one of `Haut de Turgeau` (line 29)
7. a number the map does not have is placed by estimate, up to 1.1 km away (lines 2, 6, 11, 16, 21, 30, 31)
8. a street asked without a number answers at its middle, up to 1.1 km away (lines 13, 23, 24, 28, 36, 40, 42,
   43, 45, 46)
9. a number before a numbered street can swap with it: `46, Delmas 33, Delmas` answers `Delmas 46` (no line of
   the csv)
