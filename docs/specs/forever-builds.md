# The two builds of WoW Forever

The data tables and the interface files of Forever are from different builds of the client.

| Part | Build |
|---|---|
| Data tables: spells, talents, items, achievements, currencies, group finder, races, skill lines, maps | 1.60.1.71619 |
| Interface files (`data/blizzard/blizzard-ui-builds/wowforever.json`), atlas, global strings, global colors | 1.60.1.70707 |
| Native lists: names of functions and methods, security flags, enums | 1.60.1.70707 |
| CVars (`data/third-party/wowless/cvars-info`) | 1.60.1.70532 |

## What it must do

- [x] `tools/classic_db2.py` holds the build of the tables. A generator for one client takes it from there or has the same number.
- [x] The interface files of 70707 load on the tables of 71619 without a Lua error, on all screens and with all stock add-ons.
- [x] A spell that is not in the tables does not exist: 1038, 19977, 19978, 19979, 25890, 25895 and 1325499 went with 71619. No list of the simulator gives them to a character.
- [x] The program needs no separate spell file. Packages and images of Forever have none.
- [ ] An optional Forever Docker image has the interface files of `data/blizzard/blizzard-ui-builds/wowforever.json`; their paths equal `data/blizzard/blizzard-ui-files/wowforever.txt`. Not checked by an image build.
- [x] The default Docker workflow publishes only Retail images.
- [x] Atlas, global strings and global colors stay with the interface files, because these files use their names.

## Files that name 70707 on purpose

- `data/blizzard/db2/wowforever-1.60.1.70707`: `GlobalColor` and `UiMap` are equal in both builds. The other files are evidence that no code reads.
- `data/blizzard/taxi_map_art.tsv`: `UiMap`, `UiMapArt` and `TaxiNodes` are equal in both builds.

## How it works

- `tools/gen_forever_talents.py` and `tools/gen_forever_achievements.py` write the talent and challenge catalogs.
- `wago.tools` has no rows of `TraitNodeXTraitCond` for 71619 (answer 400).

## Tests asserting this spec

- `tests/known_and_book_spells.rs`, `tests/spellbook_catalog_projections.rs`: the spell book.
