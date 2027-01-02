# admin_level_hierarchy

which area contains which, read either way: outward from a street to the country, to say
`"Rua Castro Alves, Embaré, Santos, São Paulo, Brasil"`, and downward from the country to its
states, cities and neighbourhoods, the way a directory is walked. the folder took
`src/index/hierarchy.rs`, `src/database/admin_levels_hierarchy.rs`, the tantivy index and the pass
that built it; `src/index/` is gone with them.

## where a parent is stored

an area has any number of parents — a street crossing two neighbourhoods belongs to both, a
neighbourhood straddling two cities to both — but nearly every one has a single parent. so the
smallest id is the `parent_id` of the row in `admin_levels`, and only the others, when there are any,
are rows of `admin_levels_other_parents`. the smallest is a place to store it and not a main parent:
the two are always read together, and only the `repository` of this folder reads either.

the tantivy document is one per **path**, not per admin level — a path, not the area, is the unit
of search and the unit of an answer, which is why the search index lives here and not in
`admin_level`.

## the edge points upward, the read goes down

an edge is an area and one of its parents. a root has a `parent_id` of `0`, an id no area has, and an
area not resolved yet has `NULL`. there is no index the other way, since only the tui walks down: it
reads every edge once when it opens (`load_children_by_parent`) and keeps the children in memory.

everything longer than one step is derived. `paths::paths_of(id, edges)` enumerates the paths of
an area up to the roots — most specific first and without the area itself — taking the parents in
id order and, under each parent, its own paths in the order it enumerates them. the position of a
path in that list is its **ordinal**, and it is stored nowhere: the index build and the query call
the same function over the same edges, so the ordinal in a search hit names the same path the
query rebuilds. the enumeration stops at `MAX_PATHS`, counting what it dropped, and a depth cap
ends a cycle instead of looping.

the query climbs with `repository::ancestry_of`, one statement per layer up to the roots, and the
index build reads every edge once with `load_all_edges`.

the tree is **sparse and not strictly ranked**: a street inside no neighbourhood attaches straight
to its city, and an area may sit inside another at the same level when that one is larger.

## the resolver — `resolver`

`run` answers "who contains whom" for every area without a `parent_id` yet. it loads every area
below street level with its rings, centroid and area into memory, builds an in-memory rtree over
their boxes, then walks the levels in ascending order so that the ancestors of an area are known
before its children look it up, and climbed again when a level brings a city with parts. each level runs in two phases: the geometry of the whole level in
parallel against the entries as they are, then a sequential pass, largest area first, that reduces
the candidates and records what sits above each area. a same-level parent is always strictly
larger, so that order is topological and nothing is read before it is written. streets never
contain anything, so they come last, in pages, against the same tree — on a file database up to
eight readers scan disjoint id ranges while the owning connection writes, and an in-memory
database is scanned on the calling thread, because a worker could not reopen it.

an area is asked about **where it is**, not where its centroid is: a polygon by a grid of points
over its box kept to its interior, a line by its vertices and the middle of each segment. a street
is a parent's child as soon as one sample falls strictly inside it, so it joins every area it
passes through; any other area has to put a tenth of its samples inside a more general candidate,
or half of them inside a peer of its own level, or a sloppily drawn neighbourhood would swallow the
one beside it. a point exactly on a border counts as neither in nor out: it promotes only a
**street**, and only to an area more specific than everything the street actually entered, which is
the street traced over the line two neighbourhoods share, or two parts of the city it runs in; two areas sharing a boundary are
neighbours, not one inside the other.

a street folded from several ways (below) is asked one line at a time: what a line that runs along
a border is promoted to depends on what that line entered, and asking the whole would let its
neighbours change the answer, so resolving a folded street again writes the edges folding wrote.

a city can be larger than the areas of a more general level it covers: mexico city covers whole
boroughs, chicago whole townships. an area below the state with less than half the size of a city is
never above it, and with half of its samples inside the city it is a **part** of it: the borough
hangs from the city and the street from the borough, so a street of cuauhtémoc is not one of
coyoacán. no neighbourhood holds parts, and a city that sits in two states keeps hanging from its
municipalities, because they are what tells in which state a street of it is, as in caracas.

what survives is every area the child sits in, at any level, minus the ones another survivor
already hangs from — the street inside a neighbourhood hangs from the neighbourhood, not from its
city as well, while the road that leaves its neighbourhood and runs on into the next city keeps
both. an area nobody contains is a root.

the candidates are measured from the most specific outward and an area already above one that
qualified is never measured at all, because the reduction would drop it: that is what keeps the
ring of a country out of the pass. a ring longer than five hundred edges is indexed by latitude
band when it is loaded, so a point test walks a few dozen edges instead of the whole boundary of a
state; the ring index and the point test live in `admin_level::point_in_polygon`, shared with the
country index the extraction asks which country's boundary holds an element.

## the isolated areas — `isolated`

an extract brings rows no address ever names: the neighbouring country whose boundary came with the
file and holds nothing, and the street the resolver found inside no area. `isolated` deletes both
after the resolver and before the street merge, so the fold and the two indexes work over the rows
that stay: it is `geolite exec optimize-delete-isolated-admin-levels`, which `build` runs between
`index-admin-levels-hierarchy` and `optimize-merge-admin-levels`. a base it leaves without a row,
the one a way reaching another country opened, it removes with its index, so no stage after it
meets an empty base.

the rule names two levels and reads the edges as they are. a **country without children** is a row
of level 2 that is the `parent_id` of no edge; a **street without parents** is a row of level 12
with no edge but the root one. a child is a child whatever it holds, so a country whose states are
empty stays, and no other level is touched: a state without children and a neighbourhood without
parents are left alone. the rule runs once and not to a fixed point — a country that was the only
child of another goes, and the outer one is without children only for the next run. it has no floor
either: where every row is isolated the base ends empty, and the stage after it refuses.

the house numbers of the streets leave before the rows do, and the edges of a row leave with it,
because its parent is in the row and the others reference `admin_levels(id)` and cascade on delete,
and a row that goes is the parent of none that stays, so the hierarchy still
covers every row. the search index and the areas by location are cleared before the first write, as the street
merge clears them; a run that finds nothing isolated touches neither.

## the street merge — `street_merge`

a street mapped in several ways answers several times under one label, and its numbers sit on
whichever way they were linked to. `street_merge` folds the ways of one street into one row per
direction of traffic after
the resolver has said which areas each way is in and before the search index is built, because the
rule needs the areas and the index needs the rows: it is `geolite exec optimize-merge-admin-levels`,
which `build` runs between `optimize-delete-isolated-admin-levels` and
`index-addresses`. no index stage folds on its own.

two ways of the same name are one street when they **share an area**, their post codes agree (a
missing code agrees with any, two different codes do not) and they **touch or come within 20 m**: the
end of one is within `REACH_IN_METERS` of the line of the other, which is what an avenue with a
median puts between the two halves of the street that crosses it. the rule runs to a fixed point over
the pieces as they grow, so two pieces that share an area only through what each has already
absorbed still join, which is what a second run would find: a second run finds nothing. a street
with no area never folds, since nothing says it is one street.

inside a street, `street_rows` says which ways are one row. a street is divided only when two of its
rows are the carriageways of an avenue: driven in opposite directions and side by side for at least
half of the shorter one. any other street is one row, so a street driven one way that goes on both
ways, or that changes direction halfway, is not told by a direction. in a divided street, two ways driven both ways are one row
when they are near; two one-way ways only when one goes on from the other, the end of one within
20 m of the start of the next and turning 90° at most, so the two carriageways of an avenue stay two
rows. a row shorter than 50 m is a piece of a crossing and goes to the nearest row. the rows of a
street carry the same `street_id`, the smallest id among them, and the same kind, name, post code,
road number and areas; each one keeps its `heading` and, when two go the same way, its `part`,
which the name does not show: the answer names the direction only.
resolving the hierarchy again gives the areas of the street back to all its rows.

the preset of the country says how much of the name has to be the same
(`merge_admin_levels_segments`): the kind and the name under `kind_and_name`, the name alone under
`name_only`, the default, and under `no_merge` nothing folds. under `name_only` the kind does not
count between two ways when **one goes on from the other**, beside the three conditions: an end of
one is within 20 m of an end of the other and the turn between them is 45° at most, so `Cais do
Apolo` folds into the `Avenida Cais do Apolo` it continues, and the `Calle 5` and the `Carrera 5` of
a numbered city, which cross, stay two streets. a way drawn over a line the street already holds goes back
to it under any kind. the street takes the kind of most of its length, and none when most of it has
none.

the row that survives is the one with the smallest id of its direction, and it keeps that way. its
geometry is always a multi-line holding the line of every way as the way has it, its own first and
the others in id order, and `merged_way_ids` names the way of each line by position, so the ways
whose rows are gone can still be told. a way the street already holds is told by its id, not by its
coordinates, and is not folded again: two ways drawn over the same points both stay, and folding
again what was folded changes nothing. its areas are the reduced union of the areas of its ways, which is what the
resolver answers on the folded geometry, taken over every row of the street. a street across two
neighbourhoods has two parents and answers once under each. the numbers of a way move to the survivor before its row goes,
so a merge cut short leaves no number on a street that is gone, and the edges of the ways that go
leave with them.

the areas by location hold every row and the search index each street once, under its `street_id`, so
a street of many rows does not weigh more than another. the command clears both before its first
write and says so; a run that finds nothing to fold touches neither. it needs the hierarchy to be
complete, and it refuses otherwise.

## the search index — `search_index`

one tantivy document per hierarchy row: the area's own name with its post code in both forms
(`01310-100` and `01310100`), and the names of every ancestor concatenated, each of the two folded
(lower case, no diacritics) and transformed, under the `text_transformations` of the preset of the
base alone: lower case with the diacritics kept by default. a list that folds everything adds no
field. a street's kind is in its name as the full word, once (`admin_level`'s `street_kind`). the
preset of the country of the base (`store::country_of_base`) carries the rest of the folded text: its
`spelled_numbers`, a table of numbers and their words (1 to 31 for brazil, the days of the
dates streets are named after), add a variant of every name with each whole number of the table in
the other form, so `vinte e cinco de março` finds `Rua 25 de Março` and `13 de maio` finds `Treze de
Maio`; its `level_aliases` add an alias to a row of the level they name whose name matches one
whole, so `fortaleza-ce` finds fortaleza in ceará — a table of whole names at a level, not an
abbreviation, because a substring `ce` would rewrite `cecília`, and the level is the preset's to
name, since what a level means changes from country to country. the `road_ref` of a street
(`BR-116`) joins its own name as written and without punctuation (`BR116`), the way a post code
does, so `rod br116` finds the rodovia santos dumont the br-116 is named inside a city. none of
these reach `coverage`.

the abbreviations are read on the query only, under the preset of the base (`load`), one token
at a time and never in place of it: the token typed is always asked, and its other spellings beside
it. the abbreviation of a street kind also asks for the kind's word (`r.` asks for `rua`), which is
the one the phrase bonus reads, since the index holds only the word; every other abbreviation of
the preset (`dr.`, `gral.`, `sta.`, titles a name may carry either way) asks for the other form in
both directions. `al` asks for `alameda` and stays `al`, which is also alagoas. `coverage` reads the
abbreviation of a kind as its word too (`coverage_tokens`), so `r. castro alves` is as similar to
the rua castro alves as the spelled question.

`search` runs one of three queries, the one `search_tier` names; the caller walks them in the
order of `search_tier::WALK`, each one only when the one before answered nothing — `address`'s
fan-out, across every base of the data path at once. the strict one demands
every token exactly (a compound house number is out of the text of all three where the preset turns
`search_compound_numbers` off), in the name or in the ancestry, and wins when it finds anything — phrase order
and the transformed form only re-rank that set, never widen it. the
second one is the strict one without demanding the words the caller names as optional, which the
text service fills with the words that read as a house number: `11` in `euclides da cunha 11 gonzaga santos` is a word no
document holds, so the documents covering every other word come back, and one that does hold the
number (`25` in `rua 25 de marco 100`) ranks above the ones that do not; the phrase is then the
one the demanded tokens make. it is skipped when no word is optional or none is left to demand.
the loose one takes exact and fuzzy terms as optional clauses, which covers a typo, an extra word
or partial coverage; it ranks by bm25 alone, so a document repeating half of the query outranks
one covering most of it — which is why a house number must not be what sends a query there.
the score is the raw bm25 of whichever query found the document. `last_admin_levels` and the
region filter are Must clauses with boost 0.0: they restrict the document set without touching the
score. why exact and fuzzy carry separate
boosts, and why short tokens get one edit of tolerance, is written next to the boosts in the
source.

one document per path, so the two paths of a street crossing two neighbourhoods are two
documents, and naming one of the neighbourhoods ranks its path first. a hit answers the area id
and the ordinal of the path, which is what the query needs to rebuild the same path.

`coverage(query_tokens, own, ancestors)` is the similarity the text service reports: the share of
the query's tokens found in a document's text, the text rebuilt through the same pipeline the build
runs (the name with its post code in both forms, then `tokenize`), so the similarity and the index
agree token for token.

two documents with the same score rank by area id, then by ordinal, ascending. the tie-break is
the collector's own sort key, read from the `admin_level_id` and `ordinal` fast fields inside
tantivy: the multi-threaded writer lays the documents out differently on every build, and the
scored collector prunes with block-wand and drops a document that merely ties the threshold, so a
sort after the fact would still see a different set per layout — the ids in the key are what make
the ranking a contract. `load` refuses an index missing either fast field: one built by an earlier
version reads as absent, and the cli asks for `geolite exec index-addresses`. the score in that
key is rounded to three decimals, the precision the api answers. rounding alone does not make two
identical documents tie: tantivy sums the clauses of a query in an order it picks per segment, which
separates them by an ulp when they fall in different ones, and that ulp can straddle the edge of the
rounding. so `build` ends by merging the index into one segment, where the same text always scores
the same.

`build` reads the names, post codes and levels through `admin_level::repository::load_all_names`,
so the index knows the table only through its owner. `run` is what the cli's
`geolite exec index-addresses` calls: the build, with the row count reported around it.

`load` opens the index of a base from its `index.tantivy` folder while the base is a folder, and
from the base file itself once `build` packed it, through
[`database::packed_directory`](../database/readme.md), every file of the index a range of one
mapping of the file, read without a copy.
