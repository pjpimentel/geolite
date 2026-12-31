# database

the layout of a data path and the connection lifecycle: `store` names every file and opens each

```
<data-path>/
  <name>.osm.pbf             a source, downloaded or copied in; deleted at the end of the build
  osm_data.sqlite3           layers 1–3 of every source: the ledger, the chunks and the elements; one file per data path, deleted at the end of the build
  br/                        the workshop of a country while it is written, named by its code
    data.sqlite3             layers 4–5 of the country
    house_numbers.pbf        the house numbers of its streets, absent when it has none
    admin_levels_by_location.pbf   its areas by the cell of the map they are in, absent until `index-coordinates`
    index.tantivy            its search index
  br.geolite                 the country once built: the pages of its `data.sqlite3` followed by its `house_numbers.pbf`, its `admin_levels_by_location.pbf` and the files of its `index.tantivy`, the folder gone
```

a base is a country named by the iso 3166-1 alpha-2 code of its boundary file in lower case, in
one of two shapes: the folder `br/` holding `data.sqlite3`, the two pbf files and `index.tantivy` while a build or
the `exec` stages write it, and the one file `br.geolite` once `build` packed it; a message names
a base by its label, `br/data.sqlite3` or `br.geolite` (`label_of`). `store` knows the paths (
`osm_data_path`, `base_path`, `packed_path`, `index_path_of`, which answers the packed file itself
for a packed base, and `bases`, which lists both shapes of a data path, the packed one of a country
ahead of a folder a build cut short left beside it), the country a base is named after
(`country_of_base`, the only place it is written: a base renamed is read under another preset) and the openings:
`open_ledger`, the osm_data with its ledger alone; `open_osm_data`, the same with layers 2–3, and
`open_osm_data_write`, the same after a probe connection took and released the write lock of the
osm_data, so a second process writing it is refused aloud instead of meeting `database is locked`
deep in a stage (one process at a time writes the osm data of a data path; a reader is not
detected); and `open_base_write` / `open_base_readonly` / `open_base_immutable`. `open_base_readonly` is the pipeline's read of a base another connection
of the run is writing, a resume subtracting what the base holds for instance: it follows the wal.
`open_base_immutable`, behind `query`, `http-server` and the tui, opens the file as
`file:<path>?mode=ro&immutable=1`: no lock and no wal-index, so no `-wal` or `-shm` ever appears
beside a base and a base on read-only media opens; the price is that a base written while it is
read is seen as it was, until the reader opens it again. a packed base opens the same way: sqlite
reads its pages and never looks past them.
`base_pool` is what the extraction writes through: one connection per country, opened (its folder
created) on the first row of that country, never attached, so the ten attachments sqlite allows are never in the way;
`attach_base` lets the ledger count the rows of a file in one base at a time.

## layers

```
layer 5  ·  admin_levels_other_parents the parents of an area beyond its parent_id — admin_level_hierarchy
         ·  admin_levels_by_location.pbf   the areas of each cell of the map, for the lookup of a coordinate and of a region, a file and not a table — admin_level
            ─────────────────────────────────────────────────────────────────────────────────
layer 4  ·  admin_levels               admin areas — levels 1–9 (admin_level tag), 10 (place ways), 12 (streets) — admin_level
         ·  house_numbers.pbf          address nodes linked to a street (admin_levels row), a file and not a table — house_number
            ─────────────────────────────────────────────────────────────────────────────────
layer 3  ·  osm_nodes / osm_ways / osm_relations    raw OSM primitives — osm_node, osm_way, osm_relation
            ─────────────────────────────────────────────────────────────────────────────────
layer 2  ·  osm_pbf_blob_chunks        byte ranges of each blob (header=0 / data=1)
            ─────────────────────────────────────────────────────────────────────────────────
layer 1  ·  osm_pbf_files              one row per .osm.pbf — origin (local_path, geofabrik, url) and its coverage, download state, header and counts
```

`admin_levels` and `admin_levels_by_location.pbf` are owned by [`admin_level`](../admin_level/readme.md), `admin_levels_other_parents` by [`admin_level_hierarchy`](../admin_level_hierarchy/readme.md), `house_numbers.pbf` by [`house_number`](../house_number/readme.md) and the three element tables by [`osm_node`, `osm_way` and `osm_relation`](../osm_node/readme.md); this folder keeps the connection lifecycle that creates them, the `table` trait every repository implements, the shared helpers behind their sql (`placeholders_for`, `query_by_ids`, `insert_in_chunks`) and the generic jsonb codec and `framed_file`, the framing the two pbf files share: messages preceded by their length, then an index and a footer that finds it.

layers are built roughly bottom-up (back-references: `house_numbers.pbf → admin_levels`, and the `*_count` columns on `osm_pbf_files`). `destroy_source` drops the upper layers of one file out of the shared `osm_data` — its element rows, found through the chunks they point at, and its chunks too when layer 2 goes, so the chunk index survives a `--recreate` of the osm-data stage — without a vacuum, which would rewrite every other source; `destroy_base` drops the layers of a base and vacuums.

`compact` is the end of a build: `ANALYZE`, `PRAGMA optimize`, `wal_checkpoint(TRUNCATE)` and `VACUUM` on a base, answering with the bytes before and after; `remove_osm_data_files` deletes the `osm_data` with its `-wal` and `-shm` and answers with the bytes freed.

every writable connection runs in WAL mode; the schema is stamped via `PRAGMA user_version` (`SCHEMA_VERSION`) into the osm_data and into every base: a writable open refuses a file stamped with another version. a base is created with pages of 16 kb, set before the WAL because sqlite ignores a new page size afterwards; the osm_data keeps the default.

`jsonb.rs` is the generic codec behind every `payload` column: sqlite's jsonb binary format — headers, size classes, objects and arrays — with no knowledge of what is written; each element folder's `payload` module writes its own shape with it, once per element in the extraction's decoder threads, and every reader gets it back with `JSON(payload)`.

## one file

`pack_base` and `seal_bases` are the last lines of a build. `pack` (`pack.rs`) folds the journal of
the base into its pages (`wal_checkpoint(TRUNCATE)`, then `journal_mode=DELETE`, so the one file
opens anywhere without a `-wal` or a `-shm` beside it, and refuses a file that is more than its
pages), copies the pages into `<iso>.geolite.part`, appends the pbf files beside it (`FILES_BESIDE_BASE`) and every file of the
index but tantivy's locks, then a json table of contents (the name, offset and length of each) and a 24-byte footer (the
offset and length of the table, the magic `GEOLITE1`), syncs it and renames it; the folder of the
base goes with `remove_base`. sqlite reads the pages and never looks past them — the page count in
the header bounds the database — so the file is a plain sqlite database to any tool that opens it
read-only; a writer that allocates a page would write it over the files after them, which is why a packed base
is never opened writable. `packed_base` is the read side: one mapping of the file and the table of
contents; `packed_bytes` is a range of the mapping, read without a copy by the house numbers and by tantivy, through
`packed_directory`, the read-only tantivy `Directory` over a packed base: it holds tantivy's meta
lock without a lock file, since nothing ever deletes a segment of a packed base, and refuses every
write. a `.part` left by a build cut short is not a base, and the next pack overwrites it.

`seal_bases` drops the write bits of every packed file (`seal_path`), and nothing ever lifts them:
a base built once is final. `is_sealed` is the one test, true of a packed path by its extension and
of a file without write bits, and every writer asks it first — `base_pool` takes no row for a
country whose packed file exists or whose folder is sealed (dropped and counted), the house-number
stage and `--recreate` leave a sealed base out, a write stage of `geolite exec` leaves a sealed
base as it is and refuses one named — so `open_writable` meeting a sealed file is a programming
error and panics. a base built stage by stage with `geolite exec` stays a folder, read all the
same.
