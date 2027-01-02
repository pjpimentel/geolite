# address

an address resolved from what the user typed: `Rua Januário dos Santos, 197` from a text, or the
nearest streets from a `lat,lon` pair. the concept used to be `src/query`, the last technical module
with rules of its own — the shape of the response, the reading of the input, the ranking, the
filters, the label template and the two services — and it is the second folder that is not a
table: it composes what `admin_level`, `admin_level_hierarchy` and `house_number` read and writes
nothing. the move was a move: the json of every query is byte-identical to the one `src/query`
produced, checked over the same database and the same index.

## the input — `input`

`query_input::parse` reads `<lat>,<lon>` — two numbers around one comma, whitespace tolerated,
latitude within ±90 and longitude within ±180 — and everything else is a text. the reverse order
(`lon,lat`) is not detected: nothing in the string tells the two apart, so the geographic convention
wins. the domain has no dispatcher on purpose: the cli and the http server call `parse` themselves
and pick the service, because "a text without an index" is their decision — the cli exits, the http
server answers 503 and keeps answering coordinates.

## one question, every base — `fan_out`

a data path holds one base per country (`base`: a label, an iso code, a connection held alone
while the question runs, and its optional index; `query_by_text_across`,
`query_by_coordinates_across`), and the two services take different roads through it.

a text is asked of every indexed base at once, one thread per base (`in_parallel`), and the three
queries of the index walk across the bases rather than inside each one: the exact query runs
everywhere, the next one only when no base answered it, the loose one last. a street one base
holds exactly costs the time of that base alone, and the fuzzy query of the others never runs, so
a `rua castro alves` of santos never comes beside a `rua rodrigues alves` of paraguay at half
coverage; a typo is answered by every base through the loose query, as one base answers it. the
rows of sqlite are read only for the bases that answered, in parallel too. one base answering
keeps its own order, score, then similarity, so a data path of many countries
answers byte for byte what that base answers alone; several answering are joined by `similarity`,
the coverage of the tokens, because the bm25 of two indexes scoring with their own statistics does
not compare, and the score only breaks the tie; the join cuts at ten.

a coordinate is asked of one base, the one of the country whose boundary holds the point
(`country_index::shared`, the same rule that decided where every row was written), so a street is
looked for in the base it was written to, and a point no base of the data path covers, or whose
country `countries` leaves out, answers nothing. the answer names in `databases`
(`database_status`: the label and the two services it offers, the shape `/status` reports) the
bases it asked: every base selected for a text, a base without an index included though a text
skips it, and the one base of the point for a coordinate, none when none holds it.

## the two services — `text` and `coordinates`

`base` holds the connection, the house numbers, the areas by location and the optional tantivy index; the house-number policy is the one
of the country the base is named after (`match_sources::house_number_policy`);
`query_opts` carries what the flags carry (`friendly_name_format`, `min_quality`, `bounding`,
`last_admin_levels`).

`text` is three steps the fan-out calls apart, so the index of every base is asked before the
rows of any: `region_of`, the ids of the region's envelope when a region was asked; `hits_at`,
one query of the index (`search_tier`); `matches_of`, the hits of a base read into matches.
the fts runs on the whole text — a number can be part of a street name (`25` in
`rua 25 de marco`), so nothing is stripped before the search; the words that read as a house
number (`token::house_number_words`) are handed to the index as optional, so a number no document
holds does not cost the street covering every other word its place. they are read under
`EVERY_SHAPE`, since no street and so no country is known before the search: a token only one
country reads as a number, a compound `82-52` or a postcode without a leading zero, is optional in
the second query of the search, which widens the tail of the ranking and never its top. with a
region, the ranking is
restricted inside tantivy to the ids of the region's envelope instead of being filtered after the
fts cut, so a match of the region ranked below the global cap of fifty is not lost. the suffix of a
direction (`(sentido leste)`) is taken out of the text before the search. each hit becomes one match,
and a street with a row per direction one match for each, the row that holds the number first: the
level ladder from `match_sources`, the point of the number when one was typed and placed, else the
street's resting point, `score` as the bm25 raised by the quality of the number and `similarity` as
the token coverage — the fraction of the query's tokens found exactly in the document's text, a house number
counting as uncovered, so `rua x 100` scores below 1.0. the house number of each street is placed
before its matches are built, then comes the sort by score with similarity breaking the tie; what
still ties keeps the order of the index, by area id. the filters come last.

`coordinates` asks `admin_levels_by_location` for the streets around the point (`NEAREST_DELTA_DEG`), keeps
the lines only, projects the point onto each one (`ClosestPoint`, haversine) and sorts by level and
distance. a street with a row per direction answers once, by its nearest row. there is no distance cap on streets: the region, `min_quality` and `last_admin_levels`
run on the candidates, whose leaf is the street itself, and the cut at ten happens before the
loads. the match carries the closest point and the distance in metres, and every street answers a
number: the stored one within 50 m of the point, else the one read at the closest point from the
street's own numbers or from the metres per number of the street's country, answered in
`house_number` and named
by `house_number.kind`.

## the address of a path — `path`

`address::at_path(conn, iso, id, path)` answers the one match of an area under a path already
known, the areas from the nearest one outward, without a search: it is what the tui opens at the
end of the folders walked, and what `record` answers for an id. it refuses a path the hierarchy
does not give the area, so a forged id is no address. it holds no index, so it is a function and
not a method of `address`. the match is the one the text service builds — the same ladder, label,
attributes and id, and the point of `resting_point`, or of the number when the record names one —
without a score or a similarity, which belong to a question asked.

what the three share is built once, in `match_sources::match_at`: the ladder, the label, the
attributes, the rounded point and the id of the path. each caller adds what is its own, the score
and the similarity of a text, the distance of a coordinate.

## the house-number step — `house_number`

the adapter between a street and `house_number`, run once per street before any match is built, so
a match is composed once and nothing is re-rendered afterwards. on the text path `from_query` has
`token::first_house_number` pick the number left after the street's own name tokens are removed and
`resolution::place` put it on the street's geometry; the match is built on the number's point,
with the number in `house_number` and in the label — the typed number when the street has room
for it, the number the street holds at the end it ran past when it has not, so the label and the
id carry the number answered — and `similarity` and `score` gain a bonus by the quality of the number,
added to the first and as a share of the second: 0.02 when the street stores the number typed, 0.01 when it is estimated from one or more numbers of the
street, and nothing, a risk of a poor answer, when it is estimated from no number at all or when the
street answers another number. a street split into several osm segments shares one score, and the
bonus is what lifts the segment that holds the number above the ones that estimate it, and above a
street whose text fits only a little better. a text without a number, a
compound number the street does not store and a hit that is not a street answer bare. on the
coordinate path `at_point` asks `resolution::number_at` for the number at each candidate's closest
point, the candidate carrying its geometry from `admin_levels_by_location::nearest` so nothing is read twice.
the numbers of both paths come from `house_numbers::numbers_by_admin_level`, and `reported`
turns a resolution into the `house_number` of the response, the one place a number is read from:
the number, the word of its origin (`kind`, the `scenario()` of the origin), the osm nodes it was
read from (`osm_node_ids`) and the metres per number behind it (`meters_per_number`, `null`
unless the arithmetic used it). the ladder holds only areas, and the label reads the object, with
a template (`{house_number}`) or without.

## the response — `entity`

the seven types of the json (`query_output`, `query_service`, `query_match`, `admin_level`,
`query_match_attributes`, `query_house_number`, and `house_number_scenario`, which `house_number`
owns) are the openapi schema and keep their names; coordinates are rounded to five decimals
(`round5`). the ladder of a match is built once, in `match_sources`: the paths of the ids climbed
from the edges and the metadata of the ids and their ancestors; no level of an answer carries its
shape (the polygons of countries and states are megabytes: a match with them weighs tens of
megabytes, without them a few kilobytes), the record of `/address` is the one answer that does.
every level of the ladder carries its own `post_code`, `null` when the area has none. a street
folded from several ways carries `osm_merged_way_ids`, the osm way of each line of the `wkt` its
record draws, in the order of the lines; the key is absent everywhere else, and it is read on
every query, because it also says which ways a street stands for when no shape is asked.

`query_house_number` is the number and where it came from: `kind` the word, `osm_node_ids` the
osm nodes the number was read from — the one node of a stored number, every reference of a street
that presumed it from several, the one reference it was presumed from, none from the constants —
and `meters_per_number` the metres of the street's country behind a number presumed from one reference or from
the constants, `null` for the other two. every key is always present, so a client reads the
object by its shape and not by its kind.

**one answer is one path, not one area.** a street inside two neighbourhoods answers twice, once
per path, and `matches[].id` is the uuid v5 of that path — the area ids from the root down to the
leaf, joined the way a directory path reads. it is stable while the path is, distinct between two
paths of the same area, and the same on both services. an area the hierarchy never saw still
answers once, with an empty path.

the two services still differ in two deliberate places, each at its call site rather than inside
the shared code:

| | text | coordinates |
|---|---|---|
| ancestors of one level | the chain's order | the chain reversed, so general → specific |
| the point | the number's point, else the resting point of the street | the closest point on the street |

both are the behaviour the tests pin. `attributes.post_code` is one rule on both: the first post
code met walking the path outward from the area itself, the order the label follows.

## the label — `label`

`friendly_name_format` is a template over the match: `{admin_level_<N>_name}` reads the ladder and
`{house_number}` reads `house_number`. the parse is strict — any other `{...}`, an unterminated
one or a level that is not a `u8` is an error — and it runs at the boundary
(`validate_friendly_name_format` is the cli `value_parser` and the http check), so `render` never
sees a bad template. a placeholder without a value — a level the ladder lacks, or
`{house_number}` on a bare match — swallows the literal that follows it (`"{a}, {b}, {c}"` with
`b` missing renders `a, c`) and the result is trimmed of commas and whitespace. without a template
the label is `place_label` over the match's own path: the names from the area outward, the house
number right after the area's own name, then the post codes from the root inward — one rule with
or without a number, following the path rather than the ladder, so both services write the same
label for the same path. a street with a row per direction is named with the suffix of its row, in
the label and in the ladder, in the words of `street_suffixes` of the preset. where the preset of the country sets `suppress_equal_admin_level_names`,
equal names of neighbouring ancestors are written once; the area's own name, the post codes, the
ladder and a template are left whole.

## the filters — `filter`

`parse_min_quality` reads the threshold at both edges — it is the cli `value_parser` of
`--min-quality` and the http check of `quality`, like `validate_friendly_name_format` — so the
filter never sees a value outside `[0, 1]`, which would silently empty or bypass the cut.

the region of `--bounding-wkt` is `admin_level::geometry::bounding_geometry`: the polygon for the
exact containment and its envelope for the search by location. the last pass of both services runs in one
order — quality (the similarity, or `1 - distance / 100 m` for a coordinate), then the exact
containment in the polygon (the search by location tested the envelope only) — and cuts at `MAX_RESULTS` (ten)
only after every filter, so no filter discards a match that would have made the cut.
`last_admin_levels` runs where each service reads its candidates, a term of the index on the text
path and the level of the street on the coordinate path: the leaf of a numbered street is the
street, so `12` keeps it, bare or numbered, and `30` is refused where the levels are parsed, like
any value outside the scale.

## the id and the record — `id`, `record`

one area reached through two paths is two answers, so the identity of a match is its path and not
its area. `address_id` writes it the way a directory path reads: the country of the base the row
lives in, then the osm element of every level from the root down to the leaf, `r<id>` a relation
and `w<id>` a way, then the house number answered as `n<number>`,
`br.r59470.r298204.r298442.r4282882.w255710390.n35`; a folded street is its row, the `w` of its
own way, a root alone is `br.r59470` and a street without a number ends at its way. nothing is
stored for it: `encode` reads the internal ids of the path (`admin_level::id`) and `parse` gives
them back, lowercase, the base named by the prefix, so a client can also build the id from the
`osm_*` and the `house_number` of an answer. `record` answers the match of an id again through
`path`, the number placed on the street once more by `house_number::on_street` (the same
`resolution::place` the text service uses, so the point and the origin are the ones answered; an
id naming a number the street is too short for answers the record of the number the street holds
at that end, under that number's id; a number on a leaf that is no street is no address), and
`with_shapes` then fills every level from
`wkt_by_ids` (`attach_wkt`), apart so the http server locates a record before it decides a `304`
and reads the polygons only for a `200`: the one answer that carries a shape, with nothing of a
question in it — `similarity`, `score` and `coordinates_distance_in_meters` are `null`.

## what belongs elsewhere

no rule of another concept sits here any more: the similarity is
`admin_level_hierarchy::search_index::coverage`, the numbers of a street, the 50 m rule and the
presumption along the street are `house_number`'s, the read behind the coordinate service is `admin_level::admin_levels_by_location::nearest`
and the wkt of a record comes from `admin_level::repository::wkt_by_ids`, the ways of a folded street
from `merged_way_ids_by_ids` beside it.
