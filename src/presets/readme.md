# presets
> what varies by country: how its addresses are extracted, searched and written

```
mod.rs            the types, the list of the presets and the lookups by country
default.rs        the preset of a country without one, every attribute set
<iso>.rs          the preset of one country, holding only what differs from `default.rs`
boundaries/       the outline of every country, which says which country a row is in
```

a row follows the preset of the country whose boundary holds it, never a flag. to add a country,
create `<iso>.rs`, then add its `mod` line and its entry in `COUNTRY_PRESETS` to `mod.rs`.

## the attributes

`build` in the last column means the base has to be built again for a change to show; `query` means
the next answer already has it; `both` needs the build too.

| attribute | purpose | use case | read at |
|---|---|---|---|
| `iso_3166_1_alpha_2` | names the country of the preset | `CR` is costa rica; `None` only in `default.rs` | both |
| **`extract_osm_admin_levels`** | | | |
| `admin_levels` | the osm levels an address is made of | costa rica leaves out level 5, which only the capital has | build |
| `name_priority` | the name tags to read, the first one present wins | brazil reads `name:pt` before `name` | build |
| **`house_numbers`** | | | |
| `drop_values` | texts written as a number that mean there is none | `s/n` is not stored as a house number | build |
| `max_digits` | the longest number read in a query | with 4, a postcode such as `10103` is not taken for a house number | query |
| `shapes` | the forms a number takes in a query: simple `82`, suffixed `82A`, compound `82-52` | colombia reads `82-52` as one number | query |
| `allow_hash_prefix` | reads a number written after `#` | `# 82-52` in colombia | query |
| `meters_per_number` | the metres between one number and the next, for a street with fewer than two known numbers | with 1.0, number 197 is placed 197 m from the start of a street with no known number | query |
| **`street_kinds`** | the words that open a street name, each with its abbreviations | `av. central` finds `Avenida Central` | both |
| **`street_suffixes`** | the words that tell apart the rows of one street: the way the traffic goes, and the number of the part when two rows go the same way | `Avenida 13 de Maio (sentido leste)` in brazil | query |
| **`merge_admin_levels_segments`** | which ways of a street are folded into one: `name_only` folds the near ways of one name, of two kinds only when one goes on from the other, `kind_and_name` only the ones of the same kind and name, `no_merge` none | with `name_only`, `Rua Tiradentes` and the `Avenida Tiradentes` that continues it are one street, and a `Travessa Tiradentes` that crosses it is another; with `kind_and_name` they are three | build |
| **`index_addresses`** | | | |
| `abbreviations` | any other short form and the word it stands for, either one finds the other | `dr.` finds `Doctor` | query |
| `level_aliases` | another name of one area, searched and never shown | `rua castro alves, santos, sp`: `sp` is the state of `São Paulo` | build |
| `spelled_numbers` | the numbers that names write in words | `rua 15 de novembro` finds `Rua Quinze de Novembro` | build |
| `text_transformations` | what is done to a text before the ranking compares it with the question as typed: `lowercase` makes the case not count, `fold_accents` the accents. the search finds the same addresses under any list | with `lowercase` alone, `são bento` and `SÃO BENTO` rank `São Bento` above `Sao Bento` | build |
| `search_compound_numbers` | whether the two halves of a compound number are searched as words of the address too | turned off in colombia, the `1a` of `carrera 4 1a-12` does not find `Carrera 1A` | query |
| `boosts` | the weight of each kind of text match in the ranking | only the ones of `default.rs` are read, a country cannot change them yet | query |
| **`suppress_equal_admin_level_names`** | writes once the name that neighbouring levels share | `Buenos Aires, Buenos Aires, Puntarenas` becomes `Buenos Aires, Puntarenas` | query |
| **`geometry_precision`** | the decimal places kept of the shape of a street, of an area and of a house number, 7 at most | with 5, a vertex moves 0.8 m at most | build |

`street_kinds` only grows at the end once a base was released: a base stores the position of the
kind, so a reorder or a removal renames its streets.

## the boundaries

each `<iso>.wkt` is the outline of the [geofabrik](https://download.geofabrik.de) extract of the
country, taken from `https://download.geofabrik.de/index-v1.json` and compiled into the binary. it
comes with the binary because an extract of part of a country holds no closed boundary of it.

- outlines overlap at the borders: a point inside two goes to the one it is deeper inside
  (`admin_level::country_index`).
- the index gives `VU` and `MH` to other pacific regions too; only the country's own is kept.
- a region of several countries (`gcc-states`, `israel-and-palestine`, `senegal-and-gambia`) cannot
  be split: those nine countries have no boundary, and a row of theirs goes to the nearest country
  that has one.
- the index has no outline of its own for ten countries of the caribbean (`AG`, `BB`, `DM`, `DO`,
  `GD`, `HT`, `KN`, `LC`, `TT`, `VC`): theirs is the `admin_level=2` relation of openstreetmap, with
  the territorial waters, simplified to 0.002°. © openstreetmap contributors, odbl 1.0.

the other files and `boundaries/mod.rs` are generated from the index by a script kept outside the
repository, which does not know these ten: keep their files and their lines when running it. rebuild
the e2e world after generating them.
