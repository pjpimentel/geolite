# decisions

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
