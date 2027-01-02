# decisions

## **2026-12-27**

1. the coordinates of a base are kept at 5 decimals instead of 7, because the answers already round to five and the shapes are a large part of the disk.
2. the data of a base moves gradually from sqlite to typed files of our own, protobuf in the spirit of `.osm.pbf` and uncompressed, each shaped for the one way it is read, because the tables and their indexes are most of the disk; the house numbers are the first.
3. the country of a base is the name of its folder or file and is no longer stored in the rows, because each country already keeps its own base; renaming a base changes the preset it is read under.

## **2026-12-19**

1. the quality tests are structured by country and by service (geocode today, places and autocomplete to come), each pair with its own parameters asked on the real map of the country, to guarantee the behavior of each service in each country across the versions.

## **2026-12-16**

1. the geometries of a base are stored as twkb at precision 7 instead of the spatialite wkb layout, because they were most of the disk and twkb takes about a quarter of it without losing a coordinate of osm.

## **2026-12-12**

1. a street is only a named road or square, no longer every named way, for two reasons: the quality of the queries, where a stadium, a mall or a railway was answered as a street with a house number, and the places api to come, where those ways belong as places and not as streets.

## **2026-10-17**

1. each country keeps its own database and its own search index to scale the application of the presets per country and one server answering many countries.

## **2026-09-26**

1. the e2e battery over real data is the only regression battery: no unit tests are written, and each guard lives in a scenario.

## **2026-09-05**

1. added e2e tests to ensure regression quality.
2. split the cargo release from the docker release to decouple them.
3. the domain refactor is delivered one domain at a time, and each domain gets a patch version.

## **2026-08-02**

1. add more unit tests to cover more than 90% before start refactoring some parts.

## **2026-06-28** (before public release)

1. rewrite from deno/node to rust due limitations on memory control and multi threading.
2. pre-process admin level hierarchies to optimize text search.
3. drop the usage of spatiallite (sqlite extension) to decouple from sqlite.
4. split sqlite database between osm data and data to speed up optimization.
5. drop sqlite fts (trigam or unicode61) in flavor of tantivy.
