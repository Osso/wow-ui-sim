# Forever atlas data

## Contract

- `client-wowforever` uses atlas and element data from the pinned UI build `1.60.1.70707`, never the retail atlas database.
- Explicit `wow-cli generate atlas --csv-dir DIR --listfile FILE --output FILE --elements-output FILE` reads slice data only from DIR. Without options, existing input/output paths and retail slice override remain unchanged.
- Atlas CSV requires named `ID`, `FileDataID`, `UiTextureAtlasSetID`, `AtlasWidth`, `AtlasHeight`, and `UiCanvasID` columns in any order. Missing columns and rows whose field count differs from the header fail explicitly; numeric errors identify the row and column. No positional or set/canvas defaults are accepted.
- Named CSV atlas dimensions account for set/canvas columns. Public element names resolve from default-set (`1`), atlas-canvas (`1`) members. A member with canvas `2` yields no alias when a matching 1× member exists, regardless of row order; otherwise its logical alias dimensions are half its physical dimensions, except where `OverrideWidth` or `OverrideHeight` explicitly supplies that axis. Committed member names retain their own dimensions and UVs remain physical atlas coordinates. Existing 1× aliases remain unchanged. This is an inference from build `1.60.1.69913` DB2 member metadata and paired 1×/2× rows, not native canvas-selection conformance.
- Element 35224 (`UI-HUD-Minimap-Frame-Cycle`) exposes 42×42 geometry from atlas 3944 (FDID 8026705), with horizontal UV bounds 256/512 to 298/512 and vertical bounds 281/512 to 323/512.
- Element 37737 (`UI-Character-Info-Stat-StoneBG3`) exposes 233×60 geometry from atlas 4113 (FDID 8175457). The Camelot character stats pane anchors to the bottom of this region; the region must have valid geometry for ScrollBox row allocation.

## Reproduction

Source exports and a relevant community-listfile subset live in `data/db2/wowforever-1.60.1.70707/`; `atlas-provenance.json` records hashes and unresolved IDs.

```text
wow-cli generate atlas --csv-dir data/db2/wowforever-1.60.1.70707 --listfile data/db2/wowforever-1.60.1.70707/listfile.csv --output crates/sim-data-profile/data/atlas_wowforever.rs --elements-output crates/sim-data-profile/data/atlas_elements_wowforever.rs
```

Generation emits 20,922 atlas entries and 20,816 element mappings; 896 entries are skipped. Three atlas FDIDs lack mappings. No geometry is fabricated for unresolved files; this is not complete asset coverage.

- 5193786 and 7929539: delivery is UNKNOWN; the installed `1.60.1.71139` local CASC does not deliver them and the CDN was not tested.
- 8532526: the local CASC delivers it, but it stays unmapped. Its member with an empty committed name and a zero rectangle (element 37860) would replace `bags-item-slot-blank` with empty art. Map it after the generator skips such members.

VERIFIED: 20 more FDIDs without a community path use `filedataid/<FDID>.blp`; the `1.60.1.71139` local `wowf` CASC delivers each as BLP2 with the atlas dimensions. Delivery from a `1.60.1.70707` install is not tested. SHA-256 values are in `atlas-provenance.json`.

VERIFIED: Atlas 4199 (FDID 8268365) supplies the Xbox glyphs used by the Camelot Spellbook footer. The community release `202611291806` has no path for this FDID. The generator input uses the simulator's numeric `filedataid/8268365.blp` address, not a claimed Blizzard path. The decoded 1024×1024 BLP from the archived build and local `wowf` CASC has the same content key and SHA-256; see `atlas-provenance.json`.

## Proof

- `tests/wowforever_atlas.rs`: Lua lookup, `Texture:SetAtlas(true)` alias/explicit geometry, and element identity. Two focused atlas cases passed in final scoped verification at `72d6d8b45`.
- `src/bin/wow_cli/gen_atlas_tests.rs`: concrete CSV fixture, canvas choice, generated geometry and local slice output.
- Full startup and rendering acceptance are separate integration gates.
