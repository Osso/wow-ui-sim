# Forever atlas data

## Contract

- `client-wowforever` uses atlas and element data from the pinned UI build `1.60.1.70707`, never the retail atlas database.
- Explicit `wow-cli generate atlas --csv-dir DIR --listfile FILE --output FILE --elements-output FILE` reads slice data only from DIR. Without options, existing input/output paths and retail slice override remain unchanged.
- Atlas CSV requires named `ID`, `FileDataID`, `UiTextureAtlasSetID`, `AtlasWidth`, `AtlasHeight`, and `UiCanvasID` columns in any order. Missing columns and rows whose field count differs from the header fail explicitly; numeric errors identify the row and column. No positional or set/canvas defaults are accepted.
- Public names are element names, ignoring letter case. The name of a member does not resolve.
- Each element has one entry for the member the client uses ([Member selection](#member-selection)).
- Element 35224 (`UI-HUD-Minimap-Frame-Cycle`) exposes 42×42 geometry from atlas 3944 (FDID 8026705), with horizontal UV bounds 256/512 to 298/512 and vertical bounds 281/512 to 323/512.
- Element 37737 (`UI-Character-Info-Stat-StoneBG3`) exposes 233×60 geometry from atlas 4113 (FDID 8175457). The Camelot character stats pane anchors to the bottom of this region; the region must have valid geometry for ScrollBox row allocation.

## Member selection

The native rule, from the decompiled client (clean-room answer 216). It holds for every client table.

1. The wanted atlas set is `1` if `UiTextureAtlasSet` has the row with ID `1`, else `0`. An atlas of a client without the set field is in set `0`. Forever 70707 has the row; Retail and PTR have no such table and use `--no-atlas-sets`.
2. A member whose atlas set is neither `0` nor the wanted set is not used.
3. The canvas of a member is its own `UiCanvasID` if not `0`, else that of its atlas, else `1`.
4. The first member on the preferred canvas in the wanted set wins. Else the members of the wanted set come before those of set `0`; in that group the largest canvas height not above the preferred one wins, else the smallest; of equal heights the first.
5. Logical size is the pixel size scaled by `1024 / canvas width` and `768 / canvas height`. `OverrideWidth` and `OverrideHeight` are logical sizes and replace it.
6. A member with no name or an empty rectangle is not used if the element has another member.
7. An element whose chosen file has no listfile path has no entry; no other member takes its place.

The preferred canvas of the table is `1`. A `hires:<element>` entry holds the choice for preferred canvas `2`, where that is another member on canvas `2`; the renderer draws it at the size of the element.

Known limit: the Retail and Forever clients can prefer the high resolution canvas. The table then gives the size, file and crop of the canvas `1` member.

"First" is the first row of the member export. The order the native client has is UNKNOWN; it matters where members of equal rank differ, for example the Retail `redbutton-exit` pair (18×19 and 36×38, both canvas `1`).

## Reproduction

Source exports (with `UiCanvas.csv` and `UiTextureAtlasSet.csv`) and a relevant community-listfile subset live in `data/db2/wowforever-1.60.1.70707/`; `atlas-provenance.json` records hashes and unresolved IDs.

```text
wow-cli generate atlas --csv-dir data/db2/wowforever-1.60.1.70707 --listfile data/db2/wowforever-1.60.1.70707/listfile.csv --output crates/sim-data-profile/data/atlas_wowforever.rs --elements-output crates/sim-data-profile/data/atlas_elements_wowforever.rs
```

The committed tables are older than this contract until they are generated again. Two atlas FDIDs lack mappings. No geometry is fabricated for unresolved files; this is not complete asset coverage.

- 5193786 and 7929539: delivery is UNKNOWN; the installed `1.60.1.71139` local CASC does not deliver them and the CDN was not tested.
- 8532526: the local CASC delivers it; mapped to `filedataid/8532526.blp`. Its member with an empty name and a zero rectangle (element 37860) does not replace `bags-item-slot-blank`.

VERIFIED: 20 more FDIDs without a community path use `filedataid/<FDID>.blp`; the `1.60.1.71139` local `wowf` CASC delivers each as BLP2 with the atlas dimensions. Delivery from a `1.60.1.70707` install is not tested. SHA-256 values are in `atlas-provenance.json`.

VERIFIED: Atlas 4199 (FDID 8268365) supplies the Xbox glyphs used by the Camelot Spellbook footer. The community release `202611291806` has no path for this FDID. The generator input uses the simulator's numeric `filedataid/8268365.blp` address, not a claimed Blizzard path. The decoded 1024×1024 BLP from the archived build and local `wowf` CASC has the same content key and SHA-256; see `atlas-provenance.json`.

## Proof

- `tests/wowforever_atlas.rs`: Lua lookup, `Texture:SetAtlas(true)` alias/explicit geometry, and element identity. Two focused atlas cases passed in final scoped verification at `72d6d8b45`.
- `src/bin/wow_cli/gen_atlas_tests.rs`: concrete CSV fixture, canvas choice, generated geometry and local slice output.
- Full startup and rendering acceptance are separate integration gates.
