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

The native rule, from the decompiled client (clean-room answers 216, 225 and 229; 229 gives rules 1 to 4 and the order as VERIFIED for Forever 1.60.1.70707). It holds for every client table; only a table with the set field has a set other than `0`.

1. The wanted atlas set is `1` if `UiTextureAtlasSet` has the row with ID `1`, else `0`. An atlas of a client without the set field is in set `0`. Forever 70707 has the row; Retail and PTR have no such table and use `--no-atlas-sets`.
2. A member whose atlas set is neither `0` nor the wanted set is not used.
3. The canvas of a member is its own `UiCanvasID` if not `0`, else that of its atlas, even if that is `0` too. A member without a `UiCanvas` row has canvas height `0`: it ranks below every canvas.
4. The first member on the preferred canvas in the wanted set wins. Else the members of the wanted set come before those of set `0`; in that group the largest canvas height not above the preferred one wins, else the smallest; of equal heights the first.
5. The size is `OverrideWidth` and `OverrideHeight` where above `0`, else the committed rectangle. Logical size is that size scaled by `1024 / width` and `768 / height` of the canvas of the chosen member, override too. Without a canvas row it is not scaled. A fraction is kept: the client does not round.
6. A member with no name or an empty rectangle is not used if the element has another member.
7. The client does not look at the texture file when it chooses (clean-room answer 218). A chosen file with no listfile path keeps its entry and size, as `filedataid\<FDID>`; only the picture can be absent. No other member takes its place.
8. A chosen atlas with file ID `0`, or a member with no atlas row, gives no entry, as for an unknown name.

The preferred canvas of the table is `1`. A `hires:<element>` entry holds the choice for preferred canvas `2`, where that is another member on canvas `2`; the renderer draws it at the size of the element.

### Forever 70707 sets

Read from the pinned Wago export by script:

- `UiTextureAtlasSet` has one row, ID `1` (VERIFIED). The wanted set is `1`.
- Of 2,826 atlases, 239 have set `1` and 2,587 set `0` (VERIFIED). Of the 129 atlases with a member named `-c60`, 123 have set `1` and 6 set `0` (VERIFIED). The rule does not read the name.
- `groupfinder-button-cover` (element 3975) uses atlas 4252, set `1`: 418×67, not the 300×46 member of atlas 236, set `0` (VERIFIED for the export).
- Against the committed table, 732 element names change their file or texture coordinates on generation, 270 of them their size too (VERIFIED by a Python copy of the generator; the generator itself was not run).

Known limit: the Retail and Forever clients can prefer the high resolution canvas. The table then gives the size, file and crop of the canvas `1` member.

### Size and crop (clean-room answers 225 and 226)

The builds read are Retail 12.1.5.70688 and Mists 5.5.4.70631; what these statements give for the pinned exports is INFERRED.

- Override replaces the unscaled size and is then divided by the canvas factor, as the rectangle is (VERIFIED, both builds). `CommittedFlags` and the member name do not change the size (VERIFIED, both builds).
- The canvas is that of rule 3: VERIFIED for Mists and Retail 12.1.5; Forever not rechecked.
- The size function does not round, so 19.5 stays 19.5 (VERIFIED); that Lua receives the fraction is INFERRED.
- A missing `UiCanvas` row leaves the size unscaled (VERIFIED). A row with width or height `0` gives `1×1` on Retail and the unscaled size on Mists (VERIFIED); no pinned export has such a row.
- `GetAtlasInfo`, XML `useAtlasSize` and Lua `SetAtlas` use this size. Retail: VERIFIED. Mists: VERIFIED for `GetAtlasInfo` and `SetAtlas`, INFERRED for XML.
- `rawSize` is the member rectangle: not scaled, override ignored (VERIFIED).
- UVs come from the atlas row size, not from the file, and the canvas does not change them (VERIFIED).
- Examples (numbers INFERRED): `UI-Frame-DiamondMetal-Header-CornerLeft` is `32×39` with `rawSize` `64×78` on Mists; `UI-HUD-MicroMenu-SpecTalents-Mouseover` is `16×20.5` and `UI-HUD-MicroMenu-Professions-Mouseover` `32×41` on Retail.

The table holds the size as a fraction and the member rectangle as `raw_size`. Layout and Lua get the fraction. Slice margins are counted in whole units of the size: a fraction is cut there.

`GetAtlasInfo` returns `rawSize` as a `vector2` with fields `x` and `y` on the clients whose API files declare it: Retail, PTR, Forever, Mists, Era and Anniversary. Wrath ships no API files and returns none.

### Order

"First" is the order of the member records in the `UiTextureAtlasMember` DB2 file. The plain Retail records are in ascending row ID order (VERIFIED), so the generator sorts the members of an element by row ID. That the files of the other clients have the same order is VERIFIED by clean-room 229 for Forever and INFERRED for the others. The CSV row order of the exports and row ID order give the same file and rectangle for every element of the Retail 70448, PTR 70493, Forever 70707, Mists 70268 and Era 70003 exports (VERIFIED by script). It matters where members of equal rank differ, for example the Retail `redbutton-exit` pair (18×19 and 36×38, both canvas `1`): the 36×38 member has the lower ID.

### Known limits

- Encrypted sections follow the plain section in the DB2 file. The exports do not mark their rows, so these rows are sorted by ID with the others.
- Hotfixes change the order: a member that a hotfix adds or changes goes behind the unchanged members, and a removed member leaves the list. The pinned exports are default Wago exports, and the tables apply no hotfix. A Wago export with `useHotfixes=true` differs from the pinned one where hotfixes exist; no column marks the rows. Forever 70707 differs in nameplate art (25 elements on 2026-12-24); Retail 70448 and PTR 70493 do not differ.
- A member with no atlas row is left out before the choice, so another member of the element can take its place. No pinned export has such a member.

## Reproduction

Source exports (with `UiCanvas.csv` and `UiTextureAtlasSet.csv`) and a relevant community-listfile subset live in `data/db2/wowforever-1.60.1.70707/`; `atlas-provenance.json` records hashes and unresolved IDs.

```text
wow-cli generate atlas --csv-dir data/db2/wowforever-1.60.1.70707 --listfile data/db2/wowforever-1.60.1.70707/listfile.csv --output crates/sim-data-profile/data/atlas_wowforever.rs --elements-output crates/sim-data-profile/data/atlas_elements_wowforever.rs
```

The committed tables are older than this contract until they are generated again. Two atlas FDIDs lack mappings; this is not complete asset coverage.

- 5193786 and 7929539: delivery is UNKNOWN; the installed `1.60.1.71139` local CASC does not deliver them and the CDN was not tested.
- 8532526: the local CASC delivers it; mapped to `filedataid/8532526.blp`. Its member with an empty name and a zero rectangle (element 37860) does not replace `bags-item-slot-blank`.

VERIFIED: 20 more FDIDs without a community path use `filedataid/<FDID>.blp`; the `1.60.1.71139` local `wowf` CASC delivers each as BLP2 with the atlas dimensions. Delivery from a `1.60.1.70707` install is not tested. SHA-256 values are in `atlas-provenance.json`.

VERIFIED: Atlas 4199 (FDID 8268365) supplies the Xbox glyphs used by the Camelot Spellbook footer. The community release `202611291806` has no path for this FDID. The generator input uses the simulator's numeric `filedataid/8268365.blp` address, not a claimed Blizzard path. The decoded 1024×1024 BLP from the archived build and local `wowf` CASC has the same content key and SHA-256; see `atlas-provenance.json`.

## Proof

- `tests/wowforever_atlas.rs`: Lua lookup, `Texture:SetAtlas(true)` alias/explicit geometry, and element identity. Two focused atlas cases passed in final scoped verification at `72d6d8b45`.
- `src/bin/wow_cli/gen_atlas_tests.rs`: concrete CSV fixture, canvas choice, generated geometry and local slice output.
- Full startup and rendering acceptance are separate integration gates.
