# PTR atlas data

## Contract

- `client-ptr` uses atlas and element data from the pinned UI build `12.1.7.70493`, never the Retail atlas database. See [Retail](retail-atlas-data.md) and [Forever](forever-atlas-data.md).
- The PTR `UiTextureAtlas` export has `UiTextureAtlasSetID`, but every row has set `0`. Generation uses `--no-atlas-sets`: the default-set filter would create no public element-name alias.
- A name that the PTR tables do not have does not resolve, even when another client's table has it.
- Two members can have one committed name; the first CSV row is kept. `decor-controls-settings-pressed` therefore resolves to FDID 6654379 (36×36), its `default` and `active` siblings to 2x art. Which member the native client selects is UNKNOWN.

## Reproduction

Source exports and the listfile subset are in `data/db2/ptr-12.1.7.70493/`; `atlas-provenance.json` records hashes and unresolved IDs.

```text
wow-cli generate atlas --csv-dir data/db2/ptr-12.1.7.70493 --listfile data/db2/ptr-12.1.7.70493/listfile.csv --no-atlas-sets --output crates/sim-data-profile/data/atlas_ptr.rs --elements-output crates/sim-data-profile/data/atlas_elements_ptr.rs
```

Generation emits 18,091 atlas entries and 20,370 element mappings; 427 rows are skipped (duplicate names and five FDIDs without a community path). This is not complete asset coverage.

## Proof

- `crates/sim-data-profile/tests/catalog_selection.rs`: `ptr_atlas_rows_come_from_the_ptr_export`.
- Drawing with PTR art is not proven by this contract.
