# Classic atlas data

## Contract

- `client-mists` uses atlas and element data from build `5.5.4.70268`.
- `client-era` and `client-anniversary` share the data of build `1.15.9.70003`.
- `client-wrath` has no atlas export for 3.3.5a and uses the [shared Retail data](retail-atlas-data.md). Its UI files name no atlas.
- The Mists and Era `UiTextureAtlas` exports have no atlas-set column. Generation uses `--no-atlas-sets`.
- A name that the table of the client does not have does not resolve, even when another client's table has it. Both tables lack `kiosk-button`.
- Both tables lack the `-2x` frame names that `PortraitFrameTemplateMixin:OnLoad` sets with `useHighResolutionUITextures`. For `ui-frame-portrait-2x`, `ui-frame-topcornerright-2x`, `ui-frame-botcornerleft-2x` and `ui-frame-botcornerright-2x`, the simulator gives the element without the ending. This is a simulator stand-in, not client behavior.
- Element names and member selection follow the [member selection rule](forever-atlas-data.md#member-selection), including its known limit at high resolution.

## Reproduction

Source exports and listfile subsets are in `data/blizzard/db2/mists-5.5.4.70268/` and `data/blizzard/db2/era-1.15.9.70003/`; `atlas-provenance.json` in each records URLs and hashes. Every FDID has a community path.

```text
wow-cli generate atlas --csv-dir data/blizzard/db2/mists-5.5.4.70268 --listfile data/third-party/wow-listfile/db2/mists-5.5.4.70268/listfile.csv --no-atlas-sets --output crates/sim-data-profile/data/blizzard/atlas_mists.rs --elements-output crates/sim-data-profile/data/blizzard/atlas_elements_mists.rs
wow-cli generate atlas --csv-dir data/blizzard/db2/era-1.15.9.70003 --listfile data/third-party/wow-listfile/db2/era-1.15.9.70003/listfile.csv --no-atlas-sets --output crates/sim-data-profile/data/blizzard/atlas_era.rs --elements-output crates/sim-data-profile/data/blizzard/atlas_elements_era.rs
```

## Proof

- `crates/sim-data-profile/tests/catalog_selection.rs`: `classic_atlas_rows_come_from_the_client_export`.
- Drawing with Classic art is not proven by this contract.
