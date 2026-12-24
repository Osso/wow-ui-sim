# `C_UIColor.GetColors`

## Versioned Evidence

- **VERIFIED (Retail 12.1.5.70688, R88o.3):** native `C_UIColor.GetColors` uses registration flag 3, ignores arguments, returns one fresh table, copies `ColorMixin` members, and exports packed `GlobalColor` values through a tag-keyed tree.
- **VERIFIED (local CASC Retail 12.1.5.70783):** FileDataID 4328468 contains 362 physical rows and 5 copy rows; the CSV has 367 rows and no unreadable records.
- **INFERRED:** the 70688 native cache rules apply to the 70783 `GlobalColor` snapshot. These are separate client builds; do not report the mapping as verified.
- **VERIFIED (local Retail 12.1.5.70783 DB2):** the source has six duplicate tag keys. **INFERRED (R88o.3 rules applied to the 70783 rows):** first-inserted deduplication leaves 361 exported tags.

## Requirements

### Publication and arguments

- **VERIFIED (R88g.3.q3, commit `5faa73d5ae`):** publish `C_UIColor.GetColors` to `_G` and `__secureenv` as distinct flag-3 function objects with the same native handler.
- **VERIFIED (native Retail 12.1.5.70688):** ignore all supplied arguments without conversion or rejection.
- **VERIFIED (native Retail 12.1.5.70688):** return exactly one fresh dense array table. An empty export returns one empty table.

### Catalog feed and export

- **VERIFIED (native Retail 12.1.5.70688):** visit main row-ID entries by ascending ID, then auxiliary copy entries by ascending ID. Do not merge both phases into one ID sort.
- **VERIFIED (native Retail 12.1.5.70688):** compare `LuaConstantName` keys case-sensitively as unsigned bytes. Compare the shared byte range first, then string length.
- **VERIFIED (native Retail 12.1.5.70688):** keep the first inserted row for each equal key; discard later duplicates.
- **VERIFIED (native Retail 12.1.5.70688):** do not filter empty tags or row flags. Before initialization, the source cursor skips invalid index entries and entries that resolve to no row or its excluded row; these cursor skips are not content filters.
- **VERIFIED (native Retail 12.1.5.70688):** export the unique rows in ascending tag-key order, not feed order.
- **VERIFIED (local CASC Retail 12.1.5.70783):** the pinned CSV has 367 decoded rows and no unreadable records. **VERIFIED (generator output):** the simulator export has 361 tags under its feed and deduplication rules. The API test pins the expected count and eight literal tag/packed-ARGB sample rows from the CSV, with expected f32 channel values, then checks strict byte-sorted output; these are snapshot assertions, not proof of native 70783 parity. **INFERRED (applying 70688 rules to 70783):** native output matches only if its cursor skips no additional rows absent from the merged CSV.

### Records and colors

- **VERIFIED (native Retail 12.1.5.70688):** create one record per exported tag with `baseTag` and a fresh `color` table.
- **VERIFIED (native Retail 12.1.5.70688):** copy the members of `ColorMixin` into each color table, then set numeric `r`, `g`, `b`, and `a` fields.
- **VERIFIED (native Retail 12.1.5.70688):** read the packed value as ARGB from the high byte to the low byte. Use its alpha byte; do not force alpha to 1.
- **VERIFIED (native Retail 12.1.5.70688):** convert each byte to `f32`, multiply by the `f32` reciprocal of 255, then publish the result as a Lua number. Do not replace this with double-precision division.
- **VERIFIED (native Retail 12.1.5.70688):** for a non-empty export, raise `unable to find mixin or metatable (ColorMixin)` when `ColorMixin` is absent or is not a table. An empty export does not need the mixin lookup.

### Original consumer and profile scope

- **VERIFIED (active Retail UI cache and consumer test):** after normal Retail startup, `Blizzard_SharedXMLBase/Color.lua` consumes `GetColors()` and publishes catalog-backed globals and `_CODE` values in the current environment. The original-consumer test checks both `_G` and `__secureenv`.
- [ ] On Retail, PTR, Mists, Era, Anniversary and Forever, only `Blizzard_SharedXMLBase/Color.lua` creates the color globals. Before it runs they are nil; `GetColors` creates none. Wrath has the hand-set values from startup.
- [ ] Before `Color.lua`, `|cnNAME:` markup on those clients does not resolve: no error, and the text keeps the line color.
- [ ] A color constant that the client does not define is nil on every client. The `_G` index creates no color.
- **VERIFIED (simulator source):** Retail, PTR, Forever, Mists, Era and Anniversary each use rows of their own client; Anniversary uses the Era table ([below](#mists-era-and-anniversary)). Wrath has no `C_UIColor`.
- **VERIFIED (PTR pin):** `UIColorDocumentation.lua:11` declares `C_UIColor.GetColors`, and the byte-identical PTR `Blizzard_SharedXMLBase/Color.lua:82` publishes `_G` `*_COLOR` globals from it.
- **VERIFIED (12.1.7.70493 export):** PTR has 373 rows and 367 tags: the 361 Retail tags with equal colors, and `EMPTY_BAG_SLOT_EFFECT_COLOR`, `SCRIBE_POINTS_COLOR`, `TRANSMOG_TOOLTIP_NOTICE_FONT_COLOR`, `GAMEPAD_SMARTNAV_CURSOR_COLOR`, `GAMEPAD_SMARTNAV_TARGETING_CURSOR_COLOR` and `GAMEPAD_TAB_INDICATOR_BUTTON_INPUT_ICON_DISABLED_COLOR`. **INFERRED:** the Retail feed, first-tag and order rules apply.
- **VERIFIED (loaded vendor files):** `SoftCursor.xml:20,52` names `BLACK_COLOR`, which neither PTR nor Forever has. On Forever, `Blizzard_NamePlateHealthBar.lua:104,106` reads `NAMEPLATE_BORDER_TARGET_COLOR` and `NAMEPLATE_BORDER_FOCUS_TARGET_COLOR` behind a nil check, and three XML files name `HOUSING_EXPERT_CONTROL_TEXT_COLOR` or `HOUSING_REWARD_TOAST_LABEL_FONT_COLOR`. The XML loader does not read these globals: it reads the rows, and a name without a row is opaque black ([XML colours](xml-colors.md)).

## Colours of native text

- [ ] Text that native code makes reads the colour from the rows of the client (Forever: the supplied catalog), not from a Lua global: tooltip lines and their default colour, item quality and item level colour getters, currency weekly-cap prefix, PvP talent link, companion link. **VERIFIED** (answer 177, Retail 70688, Mists 70631) that native named-colour lookups read GlobalColor records; **INFERRED** for the producers that the answer does not trace and for the other clients.
- [ ] A changed Lua colour global has no effect on that text.
- [ ] VERIFIED (answer 177, Retail and Mists): the currency weekly cap uses `HIGHLIGHT_FONT_COLOR` below the cap and `ERROR_COLOR` at or above it; the line uses `NORMAL_FONT_COLOR`.
- **UNKNOWN**: the colour source of `|cnNAME:` escapes, so they still follow the Lua global. The Mists currency total-cap line still uses `RED_FONT_COLOR`, which has no native use on Mists.
- Wrath has no rows. Its producers read the FrameXML constants.

## Implementation Inventory

- `data/db2/retail-12.1.5.70783/GlobalColor.csv` — pinned source rows.
- `data/db2/retail-12.1.5.70783/GlobalColor.provenance.json` — CASC, DB2, schema, copy-pair, and CSV provenance.
- `src/bin/wow_cli/gen_global_colors.rs` — `wow-cli generate global-colors` generator and feed/dedup/order rules.
- `crates/sim-data-profile/data/global_colors_retail.rs` — **VERIFIED (generator output):** generated 361-row Retail export under the inferred 70688-to-70783 mapping.
- `src/c_api/c_ui_color.rs` — C API implementation; dual publication on Retail and PTR.
- `data/db2/{era-1.15.9.70003,mists-5.5.4.70268}/GlobalColor.csv` and `global-color-provenance.json` — Classic rows. `wow-cli generate global-colors` writes `crates/sim-data-profile/data/global_colors_{era,mists}.rs` from them.
- `data/db2/ptr-12.1.7.70493/GlobalColor.csv` and `provenance.json` — PTR rows; output `crates/sim-data-profile/data/global_colors_ptr.rs`.
- `src/lua_api/globals/font_strings_collection/colors.rs` — the Wrath startup globals; the other clients get theirs from `Color.lua`.

## Tests

- `tests/c_ui_color_globalcolor.rs` — optional API test for dual publication, ignored arguments, fresh tables, mixin error/copy, count 361, eight literal tag/packed-ARGB sample rows from the pinned CSV with expected f32 channels, and strict tag order. It does not treat generated implementation data as its oracle or assert row IDs through the API.
- The same file uses `prefork_full_ui_case!` to test the original `Color.lua` consumer after Retail startup in both environments.
- `tests/ui_fix_64.rs::retail_color_loader_preserves_first_catalog_color`: preservation of the existing first-winner catalog at the stock consumer boundary. The pinned 70783 CSV has `PURE_RED_COLOR` rows 30 and 98 with different packed colors; the selected published color is row 30 (`ffcc0000`). The control is `COMPACT_UNIT_FRAME_FRIENDLY_HEALTH_COLOR` (`ff2b9305`). **INFERRED:** the matched 70688 base export has the same single conflicting name; live overrides remain UNKNOWN.
- `tests/classic_global_colors.rs` — Mists, Era and Anniversary: no color tables before the original `Color.lua`, the catalog after it, nil names, and no namespace on Wrath.
- `tests/client_color_rows.rs` — a changed Lua global does not change native tooltip text.
- `tests/color_globals.rs` — an unknown color constant is nil on every client; PTR rows; `NORMAL_FONT_COLOR` of each client; `|cnNAME:` before `Color.lua` (Retail and PTR).
- `tests/script_taint_source.rs` — a read by an addon does not taint a color constant.
- `src/bin/wow_cli/gen_global_colors.rs` — unit test for main-before-auxiliary duplicate selection, empty-tag preservation, and unsigned-byte ordering.

## Runtime Unknowns

- **VERIFIED (CSV exporter and generator source):** the merged CSV does not preserve invalid-index or excluded-row cursor state, and the generator treats every decoded row as eligible. **UNKNOWN (70783 cursor mapping):** native 70688 evidence does not identify any corresponding 70783 row IDs.
- **UNKNOWN (Retail 12.1.5.70688):** the actual loaded GlobalColor catalog and its external update schedule are runtime state. The pinned 70783 snapshot is not proof of the current live cache.
- Runtime DB2 decoding remains out of scope; the simulator uses a committed generated snapshot.

### Mists, Era and Anniversary

- **VERIFIED:** each `UIColorDocumentation.lua` declares `GetColors` as Retail does, and `Blizzard_SharedXMLBase/Color.lua` publishes `<tag>` and `<tag>_CODE` from it.
- **VERIFIED (wago.tools exports of the builds of the UI caches):** Mists 5.5.4.70268 has 219 rows and 214 tags. Era 1.15.9.70003 has 206 rows and 201 tags; Anniversary uses the Era table. The exports of 5.5.4.71089 and 5.5.4.71317, and of 1.15.9.70576 and 1.15.9.71313, have the same bytes.
- **VERIFIED (clean-room answer 171, native Mists 5.5.4.70631 and Retail 12.1.5.70688):** one record for each tag, from the first row that the native iterator meets; ascending order by the bytes of the tag; conversion by the `f32` reciprocal of 255. `GetColors` creates no globals. **UNKNOWN:** the same rules on Era; the simulator applies them (INFERRED from Mists).
- **INFERRED:** the iterator goes by ascending ID, so `PURE_RED_COLOR` is row 30 (`ffcc0000`), not row 98 (`ffff0000`).
- Vendor files read names without a row, for example `DELVES_SCENARIO_NAME_COLOR` and `DRAGONFLIGHT_RED_COLOR`. They are nil.
- [ ] Wrath 3.3.5a has no `C_UIColor`. Its `FrameXML/Constants.lua` defines its color constants.

### Forever supplied catalog

- **VERIFIED:** `UIColorDocumentation.lua:10` declares `GetColors` and the selected `Blizzard_SharedXMLBase/Color.lua:80–88` projects the returned records into named color globals.
- **VERIFIED R88h221:** the retained `GlobalColor.tsv` has 337 rows including five copy rows and duplicate tags. **INFERRED:** interpret packed words as AARRGGBB and normalize by 255; preserve row order by ID for interchange only (native iteration order UNKNOWN). A supplied catalog replaces the default rows. **VERIFIED:** `UIColorSharedDocumentation.lua:10–11` declares `DBColorExport.color` with `ColorMixin`. The simulator constructs each exported color through the existing `CreateColor` factory.
- [ ] One record and one global for each name, from the first row in ID order: 330 names in 337 rows. **INFERRED** from answer 171 (Retail and Mists). `PURE_RED_COLOR` is row 30 and `COMPACT_UNIT_FRAME_FRIENDLY_HEALTH_COLOR` is row 363.
