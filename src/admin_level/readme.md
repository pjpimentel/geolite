# admin_level

the `admin_levels` table and everything around it: a country, a state, a city, a neighborhood, a
street — each one a named area with a shape, sitting somewhere on a scale. the ddl, the queries and
the upsert live in `repository`, the areas by location in `spatial_index`, the three stages that produce the
rows behind `admin_level::extract(level)`, and the connection lifecycle in `src/database/mod.rs`
calls into the first two; `src/database/admin_levels.rs`, `src/index/coordinates.rs` and
`src/extract/admin_levels/` are gone.

## the scale — `level`

the scale every named area sits on. osm tags levels 1..11 on boundary relations; geolite extends it
with 12 for streets, which are mapped as ways rather than boundaries. a house number is not a
level: a query answers it beside the ladder, in the `house_number` of the match.

| level | name | | level | name |
|---:|---|---|---:|---|
| 1 | continent | | 7 | municipality |
| 2 | country | | 8 | city |
| 3 | region | | 9 | locality |
| 4 | state | | 10 | neighborhood |
| 5 | district | | 12 | street |
| 6 | county | | 14 | address |

**the set is closed on the way in.** `new` accepts only the levels above, and everything that
writes a level goes through it: the entity carries a `level`, the presets list `level`s, and
`--admin-level 11` is refused where it is parsed instead of travelling downstream as a number that
would quietly extract nothing. `name()` returns `&'static str`, not an `Option` — there is no
"unknown" to return, because an unnamed level cannot be constructed.

what comes back out is a `level` too: every row the repository returns carries
`admin_level: level`, read through `level_of`, which skips a row whose stored value is outside the
scale with a warning — a defence, since no release ever wrote one. `u8` survives in exactly two
places, both of them edges: the `admin_levels.admin_level` column (and the tantivy term that mirrors
it) and the `level` field of the json response. a level outside the scale is refused where it is
read: `--admin-level 11`, `--last-admin-levels 11` and `?last_admin_levels=11` all answer with an
error instead of extracting or filtering nothing; `level::parse` is the one reading of a level
from text.

ordering is by the level value — a higher level is more specific, so a street sorts after the city
that contains it — and it is implemented explicitly rather than derived, so that moving a variant
cannot silently change it.

## the identity — `admin_level_id`

an area's id is the osm id of the way or relation it came from, shifted left one bit, with the
low bit set for relations: a way and a relation that share an osm id stay distinct, the id is a
pure function of the source and never an insert-order rowid, and `osm_id()` and `kind()` read it
back. the row carries it from the stage that builds it (`from_way` or `from_relation`), so a row
without an origin cannot be built, and `relation_id()` and `way_id()` read it from the id, so no
column repeats it. a street folded from several ways (`optimize-merge-admin-levels`, in
`admin_level_hierarchy`) keeps the id of the smallest of them, and the rows of the others are gone.
a street with more than one direction of traffic has one row for each, tied by `street_id`.

the ways stay named in `merged_way_ids`, a list aligned by position with the lines of the
geometry: element `i` is the osm way line `i` came from, the street's own way first. it is `NULL` on
a row that was never folded, and there is no relation counterpart because only ways fold. it
describes the `wkb`, so the two are written by the same statement: `batch_upsert` writes `NULL`
beside the geometry and `batch_upsert_folded`, which only the street merge calls, writes the ways,
and a row a stage writes again loses the fold and its trace together.

## the kind of a street — `street_kind`

a street is stored without the word of its kind: `Rua São José` is the name `São José` and the
kind `0`, the position of `rua` in the `street_kinds` of the preset of the country of its base. the
upsert splits it (`stored`): the first word, in any case, names a kind when it is the kind's word
or one of its abbreviations and a name is left after it, so `R. São José` is stored the same way.
the street merge and the house-number linker compare the two columns as they are stored
(`load_street_names`, `streets_with_centroid`). every other read puts the word back (`read`), always
the full one with a capital, so what the search index and the answers get is `Rua São José` whatever
was written. a kind is found only at level 12, and only under a preset that lists kinds; the column is `NULL` everywhere else.

the preset is the only place the kinds are named: a base holds the position and no table of the
words, so the position is part of the format. a kind is only ever appended to the list; a reorder
or a removal renames the streets of every base built before it, and a base relabelled to another
country reads its kinds from that country's list.

## the shape — `geometry`

`admin_geometry` is the `wkb` column, written and read by `twkb`: the TWKB layout, every coordinate
a fixed-point integer written as the zigzag varint of its delta to the previous one. an area, a
street and a house number are written at the `geometry_precision` of the preset of their country,
5 unless the preset says otherwise, and the blob names its own precision. the coordinates were already rounded by
`extract-osm-pbf-data --geometry-precision`, which runs before a country is known, so a preset
above that precision has no detail left to keep. the blob carries no bounding box, and
`envelope_of` takes it from the decoded geometry. `twkb` depends on `geo` alone, so the tests read
the column with the same file. a blob that cannot be read degrades to an empty geometry with a
warning instead of failing the query.
`bounding_box` is the envelope the grid is built from; it moved here from `query` because the
persistence imported it, and a repository importing from the query layer is the wrong direction.
`bounding_geometry` is the region of `--bounding-wkt` and of the http `bounding_wkt`: the polygon
for the exact test, its `bounding_box` for the search by location and the `wkt` it was parsed from, the text
the etag of an http answer is derived from. `parse_bounding_wkt` is its one parse, the cli
`value_parser` and the http check alike, and it takes only a polygon or a multipolygon.
`nearby_pairs` finds which lines touch or come
within a reach of each other, and `fold_lines` puts the lines of the members of a piece in one
multi-line — always a multi-line, each line as its way has it, never stitched and never dropped —
and answers the way of each line beside it: the two pieces of the street merge. a way the geometry
already holds is told by its id, not by its coordinates, and is not folded again. `merged_way_ids`
is that answer and the type of the column: the zigzag varint of the delta of each id to the previous
one (`twkb::encode_ids`), zigzag because the ids follow the lines and not their own order.

## the areas by location — `spatial_index`

`admin_levels_by_location.pbf` stands beside the `data.sqlite3` of a base, or inside the packed
one, and says which areas are in each place of the map; its layout is
[`admin_levels_by_location.proto`](admin_levels_by_location.proto). the map is a grid of cells of
0.05° (`location_grid`), an area is listed in every cell its box touches, and the ids of a cell are
differences, which is why the file takes a twentieth of the rtree it replaced. a square of 10 × 10
cells is one block, the unit of a read, and `location_file` finds it by the index at the end. the
few areas with a side of 1° or more would fill hundreds of cells each, so they are listed apart
with their boxes. `run` replaces the file whole: up to eight readers scan disjoint id ranges in
parallel, and the file is written to a `.part` and renamed. `clear` removes it, and a base without
it answers no coordinate, which `coordinates_to_address` says.

a cell holds ids and no box, so it answers more than what was asked, and the two reads check the
rest on the geometry. `nearest(conn, point, envelope)` is what the coordinate service asks: the
cells narrow the streets to a window of 0.1° around the point inside the envelope, a street whose
own box is outside it is dropped, each candidate's closest point is measured on the ground, and the
answer comes most specific level first, closest first within a level, and by id when two are at the
same distance; a street that is not a line, or is empty, is dropped, and the debug output counts
why. `ids_in_bounding_box` is the region filter of the text search: an id in a cell strictly inside
the region is in it for sure, and only the ids seen in the cells of the edge have their geometry
read, because one more id would dispute the cut of the text search with the ones of the region.

## the extraction — `extract`

`admin_level::extract(conn, level, opts, on_event)` is the one way rows get into the table. the
domain decides what a level is made of; the caller only watches:

| level | stages | reads |
|---|---|---|
| any other | `relations` | boundary relations tagged `admin_level=N`, assembled into areas |
| 10 | `relations`, then `place_ways` | the same, then ways tagged `place=neighbourhood` or `suburb` |
| 12 | `streets` | named ways tagged `highway` or `place=square` the exclude rules let through |

`stages_of(level)` returns that list as `stage { level, source, ordinal, of }`, and `extract` runs
it in order, emitting an `extract_event { stage, step }` at each step: `started`; `candidates`,
from relations stages only, with how many relations the level has and how many are not extracted
yet; `progress(progress_report)` after every batch; `finished`. an event carries its stage, so a
consumer needs no state to know what it is looking at; `finished` carries how many rows the stage
kept, which is what the cli prints, the candidates being what the bar counts. the cli's renderer
keeps one bar per stage and prints the lines it always printed. `extract_opts` carries the thread
count of the relations stage, the `--name-priority` override, the name tags the loaders select and
the countries of the base.

## the country of a row — `country_index`

every row is written under the preset of the country whose boundary holds it
(`presets::for_country`), into the base named after that country, so the index and the query read
the preset back from the name of the base (`store::country_of_base`), the default one for a country
without a preset of its own. the boundary is the country's, compiled into the binary, one per country of the geofabrik
index ([`presets/boundaries`](../presets/readme.md)), never the level 2 relation of the extract:
a sub-region extract carries no closed boundary of its country, and a clipped relation never closes
into a polygon, so a base built from either would have gone under the default preset. `country_index`
is built from the boundaries once per run and asks, for every element of every level, which boundary
holds its centroid; then its first vertex, when the centroid falls in no country, a concave shape
or one drawn along a border; then the nearest boundary, whatever the distance, because an island
or a street over the water can still fall outside every outline, and each of them belongs to the
country closest to it. so every row has a country. the outlines are the ones of the geofabrik
extracts, each drawn a few kilometres into its neighbours, so a point near a border is inside two
of them: it goes to the country whose outline is farthest from it, the one it is deeper inside,
which is the true border when both outlines run the same distance past it. the point test is the
one of the hierarchy resolver, in `point_in_polygon`. the query reads the same index, built once
per process (`shared`), to send a coordinate to the base of the country whose outline holds it:
the rule that wrote the row is the one that finds it.

the country decides two things before the row is written (`extract::identity_of`): whether the
level is one the country keeps at all (`admin_levels`, the reason a brazilian `region` or
`municipality` is never a row), and which name tag names the row (`name_priority`, `name:pt`
before `name` in brazil); the loaders select every tag any country asks for (`presets::name_tags`)
and the choice is made in rust, per element. the row then goes to the base of its country
(`database::store::base_pool`, one `<iso>/data.sqlite3` per country in the data path, `<iso>.geolite` once built), whatever the
source: a country, a continent, a local file and a url write every base they touch, but one a
build sealed, which takes no row: its rows are dropped and counted (`dropped N street — the base of
their country is sealed`). a resume subtracts from the candidates what the bases already hold at
the level.

what the cli keeps is the run, not the level: the `--recreate` wipe before the loop, and after the
last level the index and the count on the ledger — the index is created once at the end because
maintaining it through the upserts is the expensive way round.

each stage reads its candidates through the element repositories (`osm_relation::repository`,
`osm_way::repository`) and writes through `repository::batch_upsert`. the relations stage assembles
the member ways of each relation into rings (`geometry::assemble_rings`), closes each ring that
comes back to its start into a polygon wound clockwise, the way spatialite's `st_buildarea` does,
and falls back to a multi-line when nothing closes; a place way closes into one polygon by the same
rule; a street is a line, even when the way is a ring, and always a multi-line, one line per way,
once its ways are folded. the points of a street run the way the traffic goes: a way tagged
`oneway=-1` is stored reversed, and `two_way` is true where the traffic goes both ways, and there the
order of the points says nothing.

## the rules — `rules`

`rules_of(level)` answers the include and the exclude filters of a level, the defaults below. a
preset cannot override them: a filter runs in sql over every way before any element is read, where
the country of a way is not known yet, and no country has asked for a rule of its own. relations
stages take no rules: they are selected by the `admin_level` tag alone. every source drops
elements without a `name`, because a nameless area cannot produce useful data.

| level | include | because | exclude | because |
|---|---|---|---|---|
| any other, and 10 | relations tagged `admin_level=N` | the simplest selection; neighbourhood boundaries are mapped as relations too | | |
| 10 | ways tagged `place=neighbourhood` | the simplest selection | | |
| 10 | ways tagged `place=suburb` | in some regions suburbs are the de-facto neighbourhood unit when `place=neighbourhood` is not mapped | | |
| 12 | ways tagged `highway`, whatever the value | a street is a way one can travel along; the name alone also let in parking lots, stadiums, railways and pipelines, one row in nine of south america | `highway` = `bus_stop`, `corridor`, `planned`, `platform`, `proposed`, `rest_area` or `services` | a stop, the inside of a building, a road that is only planned or a roadside stop, never a street |
| 12 | ways tagged `place=square` | a square is an address of its own, and many have no road around them with their name | ways tagged `place=neighbourhood` or `place=suburb` | already captured at level 10, and the row of a way has one id |
| 12 | | | ways tagged `building` | a kiosk or a gallery mapped with the path through it, named after itself |

the filter vocabulary is `osm_way::way_filter`: `rules` selects with it, and only the way's
repository knows what each variant means in sql. this table is the reference for those defaults:
a change to `rules.rs` changes it too (CLAUDE.md, rule 8).
