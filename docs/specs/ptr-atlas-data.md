# PTR atlas data

## Contract

- `client-ptr` uses atlas and element data from the pinned UI build `12.1.7.70493`, never the Retail atlas database. See [Retail](retail-atlas-data.md) and [Forever](forever-atlas-data.md).
- The PTR `UiTextureAtlas` export has `UiTextureAtlasSetID`, but every row has set `0`, and the build has no `UiTextureAtlasSet` table. Generation uses `--no-atlas-sets`.
- A name that the PTR tables do not have does not resolve, even when another client's table has it.
- Element names and member selection follow the [member selection rule](forever-atlas-data.md#member-selection), including its known limit at high resolution.

## Reproduction

Source exports and the listfile subset are in `data/blizzard/db2/ptr-12.1.7.70493/`; `atlas-provenance.json` records hashes and unresolved IDs.

```text
wow-cli generate atlas --csv-dir data/blizzard/db2/ptr-12.1.7.70493 --listfile data/third-party/wow-listfile/db2/ptr-12.1.7.70493/listfile.csv --no-atlas-sets --output crates/sim-data-profile/data/blizzard/atlas_ptr.rs --elements-output crates/sim-data-profile/data/blizzard/atlas_elements_ptr.rs
```

Five FDIDs have no community path and keep their entries as `filedataid` paths; this is not complete asset coverage.

## Proof

- `crates/sim-data-profile/tests/catalog_selection.rs`: `ptr_atlas_rows_come_from_the_ptr_export`.
- Drawing with PTR art is not proven by this contract.
