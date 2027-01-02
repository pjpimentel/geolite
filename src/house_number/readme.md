# house_number

a door number placed on a street: `Rua Januário dos Santos, 197`. the concept used to live in four
places with **two different rules in two languages** — the normalisation in the sql of the
extraction query, the link to the street as a bare `u8`, the token recognition in rust on the
query path, and the resolution beside it. the two rules disagreed, and the disagreement was a
bug: the extraction stored `addr:housenumber=82-52` intact while the query rejected that token,
kept only the `52`, matched nothing and fell into a meaningless interpolation. the folder took
`src/database/house_numbers.rs`, `src/extract/house_numbers.rs` and the parser of
`src/query/house_number.rs`; `src/extract/` and `src/query/` are gone with them, and what carries
data between the database and this folder on the query path is `address::house_number`.

## two forms, one number — `value`

| | what it is | who reads it |
|---|---|---|
| `stored_form` | what gets persisted or displayed | the writer, the api response |
| `comparison_key` | aggressively canonical: no `#`, upper case, `-` between compound parts | equality, and only equality |

`normalize` is the writing side, a port of the sql `CASE` that ran at extraction: spaces trimmed,
the empty value dropped, a lone trailing letter joined to the digits in upper case (`12 a`,
`12-a`, `12a` → `12A`), everything else kept as written; the non-values of a country (`s/n`) are
dropped after the link (`is_dropped`), under the policy of the country of the street the node was
linked to, because a node has no country before it has a street. `recognize`
is the reading side, what the query path asks of every token: a single trailing comma tolerated,
the shape checked against the policy, the digits capped at `max_digits` so a postcode never reads
as a number. `from_stored` is the third way in, for what the file hands back. the two forms are
what let the colombian nomenclature be fixed **without a rebuild**: the comparison between a typed
number and the stored ones already happened in rust, never in sql, so the key can be computed in
memory on both sides while the bytes on disk stay exactly as they were written.

```
written "16i56"  → stored_form "16i56"  → key "16I-56"
typed   "16I56"  →                        key "16I-56"   → same number
```

## written forms are a policy of the country — `policy`

`82-52` is a compound number in colombia and a range in brazil. nothing in the string tells them
apart — only the country does, so recognition is opt-in per country, through the preset
`presets::for_country` answers for the country of the street:

| form | example | enabled by |
|---|---|---|
| `simple` | `123` | every country |
| `suffixed` | `123A` (from `12 a`, `12-a`, `12a`) | every country |
| `compound` | `82-52`, `25B-48`, `16i56` | `COMPOUND_SHAPES` — colombia |
| `#` prefix | `#82`, `# 52-48` | `allow_hash_prefix` — colombia |

a compound split across several tokens (`82 - 52`) is not recognised; only a lone `#` gets a
one-token lookahead. a hyphenated pair whose first part carries a leading zero is never compound,
which is what keeps a postcode (`01310-100`) out. the policy also names the values that mean "no
number" (`drop_values`) and the metres one number takes along a street (`meters_per_number`: 3 by
default, 1 in brazil, where the fixture measures a metre a number); the preset of a country is
where it fills them in. the tags that carry the number and the street (`NUMBER_TAGS`,
`STREET_TAGS`, the first non-null wins) are constants of `policy`: they select the candidates in
sql, before any node has a street or a country.

before a street is known the query has no country either: the words of the text are read under
`EVERY_SHAPE`, the policy that recognizes every shape any country does, and they only mark the
optional tokens of the search; the number of each street is then read under the policy of the
street's own country.

## the link — `entity`

`house_number_link` is what the extraction decides: the osm node, the street it was attached to
(an `admin_level_id`), the number and the point on the street.

the link is not final: `optimize-merge-admin-levels` moves the numbers of a way it folds into
another street to the street that survives (`repository::repoint_admin_levels`), before the way's
row goes, and the numbers of a street that `optimize-delete-isolated-admin-levels` deletes leave
before its row (`repository::remove_admin_levels`).

## the number in the query — `token`

`first_house_number` walks the query's tokens and returns the first one that `recognize` accepts
and that is not a word of the street's own name — so `25` in `rua 25 de marco 100` is never the
number, and the query is never stripped of digits before the search runs. `has_house_number` is
the cheap check that lets the query path skip the whole lookup when no token can be a number, and
`house_number_words` lists every token `recognize` accepts, the words the search may find no
document for.

## where a number comes from — `scenario`

every street answer carries a number, and `house_number_scenario` is the word the api says for
where it came from, `house_number.kind`, so the enum derives the json and the openapi schema
itself. `from_osm_data` is a stored number, equal to the typed one on the text path or within
50 m of the point on the coordinate path. the other three are presumed from what the street
offers: `presumed_from_multiple_references_from_street` when it stores two or more distinct
numbers, `presumed_from_one_ref_from_street` when it stores one, and `presumed_from_constants`
when it stores none. a presumed number is an estimate, and the word is how far to trust it;
measured against the 473 numbers of the brazil fixture, leaving each one out in turn, the median
error is 15 m between two references, 17 m from one, and 160 to 250 m from the constants, against
the 267 m of the point of the street that answered before. the word is only the name of the
scenario: what the number was actually read from is `house_number_origin`, in `resolution`, and
the scenario is what the origin answers when asked for its word.

## the street as one line — `axis`

`street_axis` is the street straightened into one polyline, so that a number can be a distance
along it and a distance can be a number. it is the longest stretch of the street: the two ends
farthest apart, walking the lines that touch within 20 m (`JOIN_REACH_IN_METERS`), joined by the
shortest way between them that never turns back — a continuation may bend up to 90°
(`MAX_TURN_IN_DEGREES`), read over the last and first 30 m of the two lines. it runs in the
direction the longest line of the geometry was drawn. a line outside that stretch stays off it: a
branch, a parallel carriageway, a loose piece, and one side of a street that closes a ring; a
point on any of them reads at the nearest point of the axis. the ends are the farthest apart and
not the ends of the longest walk, which goes up one carriageway of an avenue and comes back by the
other. hiding one stored number at a time on 582 streets where the rules disagree, the error at
the 90th percentile is 119 m, against 166 m growing from the longest line by the tightest turn. a
gap the axis jumps becomes a segment of it, a bias of at most 20 m per join.

`chainage_of` is the distance along the axis to the point of it nearest to a point, with how far
off the axis the point lies; `point_at` walks the distance back into a point, clamped to the
ends. the projection scales the longitude by the cosine of the latitude, as `geometry::projected`
does, so a metre east is a metre north.

## placing it on the street — `resolution`

the **references** of a street are its stored numbers with a leading value that are not compound,
within 100 m of the axis (`REFERENCE_MAX_DISTANCE_FROM_AXIS_IN_METERS`: the far carriageway of a
wide avenue counts, a piece the axis never reached does not), one per distinct value, the first
in node id order, read as (node, value, chainage). the **factor** of a street with two or more
of them is the signed metres per number between the lowest and the highest; the **direction**
of a street with one is read from the reference itself: the numbering grows from the end of the
axis whose distance to the reference best matches the reference read as metres (`|c − v·m|`
against `|(L − c) − v·m|`, `m` the `meters_per_number` of the street's country), which is right for 87 of the
92 references on the clean streets of the fixture.

`place` answers the text path with a typed number: equal to a stored one, the stored point
(`from_osm_data`); compound, no number at all — `82-56` between `82-52` and `82-60` is not a
position on a line but a door nobody mapped, so the street answers bare; with two or more
references, the chainage in proportion between the nearest one below and the nearest one above,
or beyond every reference from the nearest extreme at the factor of the street; with one, the
reference's chainage plus the difference in numbers times the metres per number, in the direction
read from it; with none, the number times the metres per number from the start of the axis. a
chainage beyond either end of the axis is a door the street has no room for: the point is the end
it ran past, and the number answered is not the typed one but the one the street holds there —
that end read back into a number by the arithmetic `number_at` uses, rounded and never below one —
in the scenario the chainage was computed in: 300 on a 69 m square with no numbers answers `69`
from the constants, and 99999 on a street whose numbering grows towards its start answers the
number at the start. a typed number within the axis is answered as typed, on its chainage, a
suffixed one included; a stored number is never rewritten.

`number_at` answers the coordinate path with a point: a stored number within 50 m of it
(`NEAREST_MAX_DISTANCE_IN_METERS`, tighter than the 100 m of the street quality on purpose, since
a number is a point and a street is a line) is read as it is; otherwise the chainage of the
street's closest point becomes a number through the same arithmetic run backwards — in proportion
between the two references around it, beyond them from the nearest one in chainage at the factor
(the anchor's value when the factor is zero), from the one reference in its direction, or the
metres from the start over the metres per number — rounded, never below one, and never in place of
the street's own point: the coordinate path reads a number, it does not move a match.

a street with a row per direction shares its known numbers. a number between two known ones of its
own row is placed on the axis of that row; any other is placed on the axis of the whole street and
taken to the nearest point of the row, and the number is read again there when that point is more
than 100 m away.

`numbering` is what the two paths share: the references of the street, the length of its axis and
the metres per number of its country, read forward by `chainage_of` (a value into a chainage) and
back by `value_at` (a chainage into a value), with `origin()` naming the data they read. the
inverse arithmetic lives once, so the number `place` answers at an end of the axis is the number
`number_at` reads at that point.

what both answer is a `house_number_resolution`: the number, its point and its
`house_number_origin`, the data the number was read from — `osm_node` the one stored node,
`references` every reference of the street in the order of their values, `reference` the one
reference and the metres per number, `constants` the metres per number alone. the origin is what
the resolution knows; `scenario()` is the word the api says for it, and `address::house_number`
reads both into the response.

## the extraction — `extract` and `linker`

`house_number_link::extract(conn, policy, on_progress)` is the one way numbers get into a base. it
reads every node of `osm_data.osm_nodes` that carries one of the policy's number tags, keeps the
ones `normalize` accepts, and groups them into tiles of 2°; for every tile it loads the streets
(level 12 rows with a geometry) whose envelope centre falls in the tile or its eight neighbours,
and hands the
tiles round-robin to as many threads as the machine has. `linker` is the work of one tile: an
rtree over the streets' envelopes; for each candidate the street named by its `addr:street`, the
nearest of them when several share the name, and otherwise the nearest street within 0.15°. the word
of the kind may be missing on one side, up to 0.005° (some 500 m) from the street: a number of
`Cais do Apolo` is linked to `Avenida Cais do Apolo` when that is the nearer one. two different words
are weighed: a number of `Rua X` goes to `Avenida X` only within those 0.005° and unless a `Rua X`
is at most 0.001° (some 110 m) farther, because one street is often mapped as `Rua` in a stretch and
`Avenida` in the rest. the choice has to be right here, before the street merge, because the point
is written on the street chosen and the merge moves the number and not its point. the stored point is the candidate projected onto that street, and a street whose geometry is neither
a line nor an area is skipped. the links land in records of up to
8,192 numbers through `append_links`, with a `progress_report { total, processed }` after each —
`total` counts candidates and `processed` the numbers written, and the count the cli prints is the
numbers written, not the candidates: a rerun reports `0`, because a node already in the file is
skipped.

the tiles are sorted before the fan-out and the links are sorted by node id before the append, so
the file is the same on every machine, whatever the thread count; the streets are read
in id order too, so the winner of an exact tie between two streets of the same name is the same on
every run. what the cli keeps is the run: the `--recreate` wipe before it and the count on the
ledger after it.

## the file — `file`, `block` and `message`

the numbers of a base are one file, `house_numbers.pbf`, beside its `data.sqlite3` or inside the
packed base. `house_numbers.proto` is the contract, for any tool to read it: protobuf, in the
spirit of `.osm.pbf`, with the columns of a block written as differences and nothing compressed.
the file has two states, of the same messages:

```
under construction   [header] [record] [record] …
optimized            [header] [block] [block] … [index] [offset of the index] [GEOHNUM1]
```

- **under construction**, the file only grows. a record is numbers, admin levels that moved, or
  admin levels that left, and the last two act on what was written before them. `appender` syncs
  its records before the rows change in sqlite, and repeating a move or a removal changes nothing,
  so a stage cut short is completed by running it again. half a record at the end is not read, and
  the next append takes its place. `read_all` is the one place where the records are applied.
- **optimized** (`exec optimize-house-numbers`, the end of a build), the numbers are sorted by admin
  level and node, in blocks of 32 admin levels, and the index names the first admin level and the
  length of each block. it is written aside and renamed. an append to it cuts the index and puts it
  back under construction, its blocks being records like any other.

32 is measured on half of the streets of the united states: a block per admin level takes a quarter
more disk, and blocks of 128 or 512 save 1% while a query decodes more to read one street.

a number is stored as a value when its digits read back the same (`written_number`); any other
(`12A`, `82-52`, `007`) keeps its text. the point is at the precision of the header, the one the
preset of the country had when the file was created.

`reader` answers the numbers of a set of admin levels. over an optimized file it maps the bytes,
reads the index once and decodes the blocks asked, each one once; a file under construction is read
whole when it opens.

## the repository — `repository`

the candidate scan of `osm_data.osm_nodes` (`load_all_candidates`, where `normalize` runs), the
writes of the stages over the file of a base, its counts, and `house_numbers`, what a query holds of
a base: the numbers of a set of admin levels (`numbers_by_admin_level`, one `stored_number` each —
the osm node, the number and its point — in node id order, the order the first-match rules of the
resolution see, where `from_stored` runs). a base without a number has no file. the candidates come
from the shared osm_data and the streets from every base of the data path, through
`admin_level::repository` — `streets_with_centroid` for the tiles, `geometry_by_ids` for the
linker — so only the owner writes sql over `admin_levels`; each link lands in the base of its
street. `count_by_admin_level` is what the ledger reads, one base at a time.
