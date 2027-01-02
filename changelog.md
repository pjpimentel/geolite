# changelog

## **planned** - 0.0.x

1. REMOVED the web ui served at `/` by `http-server`, so the server serves only the api.
1. REMOVED `brazil.osm.pbf` from the general tests, which run on the `br.osm.pbf` of the country tests instead, so brazil has one map in the repository.
1. MODIFIED the data of a base to a storage format of our own in place of the sqlite pages, read-only and compact, so a base takes less disk to keep, download and publish.
1. MODIFIED the label of an address to write only the post code of its most specific level, so a post code is not repeated.
1. MODIFIED the preset of argentina to read the municipalities (level 7), with a label that does not repeat the city as `Rosario, Municipio de Rosario`, so a city drawn only at that level is found.
1. ADDED a repository of prebuilt data per region and schema version, with a `geolite fetch <region>` that downloads instead of building, so a user queries without the build.
1. ADDED a study of a geofabrik proxy that mirrors, caches and versions the extracts, so a build is reproducible and survives the origin being down.
1. ADDED a layer compatible with the google geocoding and places sdk (`/maps/api/geocode/json`, `/maps/api/place/*`), so a client of the sdk changes only the endpoint.
1. ADDED a feasibility study of vector tiles built from the pbf and served at `/tiles/{z}/{x}/{y}.pbf`, so it is decided whether geolite serves the map besides the geocode.
1. ADDED queries and the ledger counters to the tui, so the terminal answers what the api answers.
1. ADDED a places api to `http-server` over the areas `/address` names and the named places a base does not hold yet (a stadium, a mall, a hospital, a station), extracted as places and never as streets: a place by its osm element, its children, a text search and an autocomplete, so a client browses places instead of only geocoding.
1. ADDED location identifiers to every match of both services, a placepin code, a geohash and others, computed from the point and never stored (the placepin one through a rust crate of our own, to be published if none exists by then), so a point is said and typed as a short code.
1. ADDED a study of the presets as toml files instead of rust consts, the readability gained against the crates and the binary size it costs, so the format of a preset is decided by numbers.
1. ADDED the boundary of a country to its preset, as `boundary_wkt: Some(include_str!("boundaries/<iso>.wkt"))`, once every country with a boundary has a preset of its own (40 of 191 today), so one list holds the outline and the policy of each country.
1. ADDED a `--preset` override to `extract-osm-admin-levels`, `index-addresses`, `query` and `http-server`, every row read under the named preset instead of its country's, so a base is built and answered under one policy when the boundaries are not the ones wanted.
1. ADDED `geolite address <id>` answering the record `/address` answers, so the shapes of an address are read without the server.
1. ADDED a stored id to every address of a base, so an address is named by one key and not by its path.
1. ADDED intersections to the text search, the corner words of a country (`e/`, `entre`, `esq.`, `esquina` in cuba) read apart from the street asked, a corner of two streets answered at the point where they cross and a number between two corners checked against them, so `calle 23 esq. 12, vedado` is found as a place and `calle 14 no. 312 e/ 3ra y 5ta, miramar` finds calle 14 and not a street of its corners.

## **2027-01-02** - 0.0.27

1. MODIFIED a street to one row and one answer per direction of traffic, as `(sentido leste)` (not backward compatible), so the two carriageways of an avenue are told apart.
1. MODIFIED the numbering of a street to run between its two farthest ends, so a fork does not move its numbers.
1. MODIFIED the link of a house number to accept a street without the word of its kind, so a number of `Cais do Apolo` is found on `Avenida Cais do Apolo`.
1. ADDED `merge_admin_levels_segments` and `street_suffixes` to the presets (not backward compatible), so each country says which ways are one street and names its directions.

## **2027-01-02** - 0.0.26

1. MODIFIED the house numbers of a base from a table to a typed file of their own, `house_numbers.pbf`, with its layout in `house_numbers.proto` and an `optimize-house-numbers` stage (not backward compatible), so a base takes less disk.
1. MODIFIED the spatial index of a base from an rtree to a grid in a typed file of its own, `admin_levels_by_location.pbf`, with its layout in `admin_levels_by_location.proto` (not backward compatible), so a base takes less disk.

## **2027-01-02** - 0.0.25

1. REMOVED the index of the hierarchy by parent, the tui reading the children of every area when it opens (not backward compatible), so a base takes less disk.
1. MODIFIED the coordinates to 5 decimals, by `--geometry-precision` in `extract-osm-pbf-data` and by the `geometry_precision` of the preset for the shapes of a base (not backward compatible), so a base takes less disk.
1. MODIFIED the table of the areas to hold no derived column and to index only the levels above the street, in pages of 16 KB (not backward compatible), so a base takes less disk.
1. MODIFIED the parent of an area to a column of its row, with a table only for the areas with more than one (not backward compatible), so a base takes less disk.
1. MODIFIED the country of a base to be read from its name, a `--sqlite-path` whose name says no country being refused (not backward compatible), so the rows do not repeat it.

## **2027-01-01** - 0.0.24

1. MODIFIED the text index to one segment and fewer fields (not backward compatible), so a base takes less disk and ranks the same in every build.
1. MODIFIED the similarity and the score of a match to grow with the quality of its number, so the street that holds the number answers first.
1. MODIFIED the hierarchy to keep a borough inside its city and a street on a border in both areas (not backward compatible), so an address answers in the right part of the city.
1. ADDED `text_transformations` to the presets, `lowercase` by default (not backward compatible), so the same question ranks the same in any case.
1. ADDED `search_compound_numbers` to the presets, off in colombia, so the halves of a number such as `1a-12` no longer bring another street.

## **2026-12-27** - 0.0.23

1. ADDED presets of antigua and barbuda, the bahamas, barbados, canada, cuba, dominica, the dominican republic, grenada, haiti, jamaica, mexico, puerto rico, saint kitts and nevis, saint lucia, saint vincent and the grenadines, trinidad and tobago and the united states, with e2e tests of each, so an address of north america and the caribbean is found the way each country writes it.
1. ADDED the boundaries of antigua and barbuda, barbados, dominica, the dominican republic, grenada, haiti, saint kitts and nevis, saint lucia, saint vincent and the grenadines and trinidad and tobago, so their addresses are no longer written to the base of a neighbour.
1. ADDED prebuilt images of the united states, in five regions, and of greenland, so every country of the americas is run without a build.

## **2026-12-26** - 0.0.22

1. MODIFIED the http server from tiny_http to hyper, with an optional unix socket (`--socket-path`, `--no-tcp`), so simultaneous and kept-alive connections are answered without waiting.
1. ADDED presets of belize, costa rica, el salvador, guatemala, honduras, nicaragua and panama, with e2e tests of each, so an address of central america is found the way each country writes it.
1. ADDED `suppress_equal_admin_level_names` to the presets, on for costa rica, el salvador and nicaragua, so a label does not repeat a name.

## **2026-12-20** - 0.0.21

1. MODIFIED the presets of south america, their street kinds, abbreviations, aliases, spelled numbers, levels and house-number rules, so an address is found and named the way each country writes it.
1. MODIFIED the downloads to try a failed request three times, so a brief network failure does not end a build.
1. MODIFIED the release to rebuild every prebuilt image once the docker image is published, so a prebuilt image runs the released version.
1. ADDED a preset of french guiana, so its addresses follow its own rules.
1. ADDED e2e tests per country of south america, so each one is checked on real addresses.
1. ADDED prebuilt images of central america, canada, mexico and spain, so their countries are run without a build and their presets are reviewed on real bases.

## **2026-12-17** - 0.0.20

1. MODIFIED the geometries to TWKB on the osm grid and the hierarchy to a table without rowid (not backward compatible), so a base takes half the disk.
1. MODIFIED the dependencies to rusqlite 0.44, geozero 0.15, prost 0.14, utoipa 6, sysinfo 0.40 and md5 0.8, with only the features used, so the build runs on current crates.
1. MODIFIED the kind of a street to an id of the preset's `street_kinds`, stored apart from the name, and the abbreviations to the query only, so `R. São José` answers as `Rua São José`.
1. ADDED the titles of brazil (`visc.`, `dr.`, `cel.`…) to its preset, so `visc. de mauá` finds the rua visconde de mauá.

## **2026-12-12** - 0.0.19

1. MODIFIED the text path to answer, for a number the street is too short for, the number the street holds at the end it ran past instead of the typed one, so a number past the street is never placed on it and both surfaces read one number at an end.
1. MODIFIED the storage of a base to one file, `<iso>.geolite` in the data path holding the sqlite pages and the files of the search index, packed by `build` and read in place, so a base is one file to copy, publish and merge.
1. MODIFIED the streets of a base to the named ways tagged `highway` or `place=square`, instead of every named way but a few, so a stadium, a mall or a railway is never answered as a street with a house number (a place is no longer found by its name).
1. ADDED an e2e base of fortaleza, a partial pbf of the whole city, so the answers are measured on a second real city.
1. ADDED `quality_parameters.csv`, the addresses fortaleza and santos must answer by name and within a radius of a point of another source, and the points that must answer their street, so an address is checked both ways by adding a row.
1. ADDED a table of numbers and their words to the preset of a country and to the search index, 1 to 31 in portuguese for brazil, so `vinte e cinco de março` and `25 de março` find the same street.
1. ADDED aliases of a name at a level to the preset of a country and to the search index, the codes of the states for brazil, so `fortaleza-ce` finds fortaleza in ceará.
1. ADDED the `ref` of a street to the base and to the search index, written as osm writes it and without punctuation, so `rod br116` finds the road a city names otherwise.

## **2026-11-07** - 0.0.18

1. REMOVED the `wkt` of the admin levels from the answers of `/geocode` and `geolite query`, with the `include_wkt` option of both (not backward compatible), so an answer weighs its matches and never the ring of a country.
1. MODIFIED the id of a match into the path it took, the country of its base, the osm element of each level from the root to the leaf and the house number answered, `br.r59470.r2931354.w255710390.n197` (not backward compatible), so an answer is found again by its id and nothing is stored for it.
1. MODIFIED the web ui to ask `/address` for the shapes of the match selected, so the map draws a geometry only when one is looked at.
1. ADDED `GET /address?id=<id>` to `http-server`, the record of one match with the `wkt` of every level and its house number on its point, so a client reads the shapes of an address it already holds.

## **2026-10-23** - 0.0.17

1. REMOVED the `--preset` flag and the preset inferred from the source name, every row extracted, indexed and answered under the preset of the country whose boundary holds it (not backward compatible), so a base of many countries answers each one under its own preset.
1. MODIFIED the presets to what varies by country, one file per country named by its iso code like its boundary, so a preset is a data table beside its outline.
1. MODIFIED the storage to one base per country, `<iso>/data.sqlite3` and `<iso>/index.tantivy` in the data path, sealed read-only by `build`, taking no row from a later source and removed when no area is left in it (not backward compatible), so a data path holds the world one country at a time and a base built once is final.
1. MODIFIED `build` to take several sources, decoded into one `osm_data.sqlite3` holding the ledger and gone at the end, and to write every country they hold, with `merge` and the catalog file removed (not backward compatible), so a continent, a country and a region are built by the same command and a data path grows country by country.
1. MODIFIED `query`, `http-server` and the tui to answer over every base of the data path, a text asked of every base at once with the three queries of the index walked across them and a coordinate asked of the base of the country whose boundary holds the point, narrowed by `countries`, the bases asked named in `databases` and the tui rooted on one folder per country, so one server answers a continent in the time of one base, a street one country holds never beside the fuzzy answers of the others, and a client knows which countries answered.
1. MODIFIED the readers to open a base immutable, to open for a question only the bases it asks and all of them at once, and to load the polygons only for the final matches, so a base on read-only media answers, no `-wal` or `-shm` appears beside it and a query never reads a country it discards.
1. MODIFIED the street rules to leave out the ways tagged `boundary` or `location=underwater`, so a border line and a submarine cable are never streets.
1. MODIFIED the e2e battery to a `brazil.osm.pbf` fixture named after its country and a synthetic south-america fixture of thirteen countries with scenarios asserting one base per country and the answers over them, so the routing by boundary is homologated over a continent.
1. MODIFIED the prebuilt images to one of south america in place of one per country of it, rebuilt on the 1st and the 15th of every month, so a continent is one image to run, refreshed twice a month.
1. ADDED the boundary of every country of the geofabrik index, compiled into the binary, so the country of a row, and of a point asked, is decided against it and never against what the extract happens to hold.

## **2026-10-12** - 0.0.16

1. REMOVED the admin level 30 from the scale and from the ladder, the house number of a match carried only by its `house_number` object (not backward compatible).
1. ADDED the origin of a house number to the `house_number` of a match, the osm nodes it was read from (`osm_node_ids`) and the metres per number a presumed one was counted at (`meters_per_number`), so a number can be traced back to the data it came from.
1. ADDED an `etag` to every json answer of `http-server`, derived from the question and the version for `/geocode`, and a `304` to a request whose `If-None-Match` carries it, so a client holding an unchanged answer downloads nothing and the server computes nothing.

## **2026-10-03** - 0.0.15

1. MODIFIED both services to answer a house number on every street, stored in the osm data or presumed along the street, its origin named by `house_number.kind` (not backward compatible), so a number always lands on its most probable point.
1. MODIFIED the text search to try the query without demanding its house number before the fuzzy fallback, so a street covering every word but the number ranks first.
1. MODIFIED the map of the web ui to the openstreetmap tiles, so it renders without an api key.
1. MODIFIED the e2e battery to build under an `e2e` profile that unwinds, so the quality check compiles the dependencies once.
1. MODIFIED the `index-user-friendly-name` stage to `index-addresses` (not backward compatible), so the stage is named after what it indexes.
1. ADDED a data exporter, as a sql dump of the domain tables and as `.osm.pbf`, so the data travels to another database and sub-extracts need no osmium.
1. ADDED a study of removing each direct dependency, measured in own code, transitive crates and binary size, so which ones stay is decided by numbers.
1. ADDED the `optimize-delete-isolated-admin-levels` stage, deleting a country without children and a street without parents, so the indexes hold only areas an address can name.
1. ADDED the leaf to `geolite tui`, the deepest level opening its address, its admin levels one per line with every osm id a link, and a zoomable map, so an address is read and seen from the terminal.

## **2026-09-26** - 0.0.14

1. REMOVED the unit tests that were left, with the code that served only them, so one regression battery is left.
1. MODIFIED the cli to run one stage as `geolite exec <group>-<stage>` in place of the `extract`, `index` and `optimize` subcommands (not backward compatible), each stage refusing to run before the ones it requires, so a stage is addressed by its name and cannot run out of order.
1. ADDED e2e scenarios for every guard the unit tests held alone: the hierarchy thresholds, the defaults of `src/admin_level/rules.rs`, the house number shapes the fixture never brings, the label and scale errors, and the pbf files a stage cannot read, so the battery over real data holds them too.
1. ADDED `geolite tui`, the admin levels walked like folders one at a time as `ls -la` lists them, each folder counting the places inside it, the places lacking a level grouped first in a folder of their own and the listing narrowed by the text typed in a filter above it, in a column at most 100 wide, that prints the folder of a path when stdout is not a terminal and asks for `geolite build` when there is no data, so the data is explored from the terminal.
1. ADDED e2e scenarios for `geolite tui` over the fixture: the roots, the folders of a path, the refusal without data and the unknown path, so the downward reads of the hierarchy debut covered over real data.

## **2026-09-20** - 0.0.13

1. REMOVED the unit tests the e2e battery now covers: the merge, the http helpers and the wkt parse.
1. MODIFIED the similarity, the house number reads, the preset plumbing and the progress report to the domains that own them.
1. MODIFIED the pre-merge checks into a lint job beside the coverage one, so they run in parallel.
1. MODIFIED the resolver to ask a folded street one line at a time, so resolving it again writes the same edges.
1. MODIFIED the coordinate service to answer a street only under the areas that hold its nearest point, and to rank two streets at the same distance by id.
1. MODIFIED the text service to answer a street without a number with a point of the street, inside the area of each label.
1. MODIFIED the `wkt` of a folded street to always be a multi-line of the original lines of its ways.
1. MODIFIED `geolite merge` to carry `merged_way_ids` and to accept a source built before the column.
1. ADDED e2e scenarios for `geolite merge` and for the degraded paths the real pipeline never produces.
1. ADDED e2e scenarios for the street merge in the pipeline, the ranking of streets at the same distance and the ways of a folded street in the response.
1. ADDED `merged_way_ids` to `admin_levels` and `osm_merged_way_ids` to the response, naming the osm way of each line of a folded street, with no new schema version.
1. ADDED `optimize merge-admin-levels`, which folds the ways of one street into one row; `build` and `geolite merge` run it before the search indexes.

## **2026-09-19** - 0.0.12

1. MODIFIED the friendly name to one rule with or without a house number, so a label with a number keeps the post codes at the end.
1. MODIFIED the house number to resolve before the match is built, so the api dto carries no pipeline state.
1. MODIFIED `attributes.post_code` to one rule in both services, the most specific post code of the path, so the same street answers the same post code by text and by coordinate.
1. MODIFIED an `admin_levels` row to carry its origin as one value instead of a pair of optionals, removing the panic on an empty pair.
1. MODIFIED the domain folders to the top level of `src/`.
1. MODIFIED `cli` and `http` into `src/interfaces/`.
1. MODIFIED `bounding_geometry` and the wkt parse to one owner, `admin_level::geometry`.
1. MODIFIED the crates.io publish to use Trusted Publishing on the `crates.io` environment, so no long-lived registry token is stored.
1. ADDED `post_code` to every item of `admin_levels` in the response, so each area answers its own post code.

## **2026-09-17** - 0.0.11

1. REMOVED the unit tests that the e2e battery already covers.
1. REMOVED the columns of `admin_levels_hierarchy` that the edges already derive.
1. MODIFIED `admin_levels_hierarchy` to one edge per row, with every parent that contains an area.
1. MODIFIED `query`, `/geocode` and the search index to answer one match per path.
1. MODIFIED `matches[].id` to the uuid v5 of the path: an id stored from 0.0.10 no longer matches.
1. MODIFIED the search index to compare the score at three decimals, so two documents that tie rank by area id on every build.
1. MODIFIED `SCHEMA_VERSION` to 3: an existing database and an index built by 0.0.10 have to be rebuilt.
1. ADDED the reads that walk the hierarchy downward.

## **2026-09-14** - 0.0.10

1. REMOVED the element tables from `database`, which owns no table any more.
1. MODIFIED `query` and the search index to rank two hits with the same score the same way on every build.
1. MODIFIED `extract osm-house-numbers` to link a street's numbers in the same order on every build.
1. MODIFIED `/geocode` to refuse an invalid `quality`, and `http-server` to report the port it bound.
1. ADDED the payload and the repository of `osm_node`, `osm_way` and `osm_relation`.
1. ADDED the typed `osm_tag` selects behind the way filters and the tag aliases.

## **2026-09-13** - 0.0.9

1. REMOVED the `house_numbers`, `extract`, `optimize` and `query` mods.
1. MODIFIED the presets to carry a house number policy.
1. MODIFIED `query` and `http-server` to read a compound house number from the input and never interpolate it.
1. ADDED the `house_number` and `address` domains, with their use cases.
1. ADDED the resolve, download and delete use cases of `osm_pbf_file`.

## **2026-09-12** - 0.0.8

1. REMOVED the `admin_levels`, `admin_levels_hierarchy`, `extract/admin_levels` and `index` mods.
1. MODIFIED the cli and the http server to refuse an admin level outside the scale.
1. ADDED the `admin_level` and `admin_level_hierarchy` domains, with their use cases.

## **2026-09-07** - 0.0.7

1. REMOVED the `extract/osm_data` mod.
1. MODIFIED `extract osm-pbf-data` to take an explicit value on every include flag and to keep the blob chunk index on `--recreate`.
1. ADDED the `osm_node`, `osm_way`, `osm_relation` and `osm_tag` domains.
1. ADDED `origin_wkt` to `osm_pbf_files`, the coverage polygon of every geofabrik region.

## **2026-09-06** - 0.0.6

1. REMOVED the unit tests redundant with the e2e tests.
1. REMOVED the `osm_pbf_file` mod.
1. MODIFIED the release pipeline, splitting the crates publish from the docker publish.
1. MODIFIED `build` to accept a direct url as source.
1. ADDED the `osm_pbf_file` domain (not backward compatible).

## **2026-08-30** - 0.0.5

1. REMOVED the unit test files from the crates publish.
1. MODIFIED `build` to not download the pbf index.
1. ADDED the end to end test solution.

## **2026-08-04** - 0.0.4

1. REMOVED dead code from the cli download command.
1. MODIFIED the cli progress bars to stay hidden under cargo test.
1. ADDED presets for guyana, paraguay, peru, suriname, uruguay, venezuela, netherlands and switzerland.

## **2026-08-02** - 0.0.3

1. ADDED presets for chile, colombia and ecuador.
1. ADDED a user-agent to the http requests.

## **2026-07-11** - 0.0.2

1. REMOVED the test files from the sonar analysis.
1. MODIFIED the http server to fix the sonar security findings.
1. MODIFIED `Cargo.lock` to fix the audit report.
1. ADDED presets for portugal, argentina and bolivia.
1. ADDED a shutdown signal handler.

## **2026-06-28** - 0.0.1

1. first public version :)
