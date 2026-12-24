# Item quality colors

The item quality color API reads the color override store, then the client GlobalColor row. The implementation is in `src/c_api/item_quality_color.rs`.

## What it must do

- [ ] VERIFIED (clean-room answer 177, Retail 70688, Mists 70631; INFERRED for Era, Anniversary and Forever): the override record wins (quality 8 uses override 7). UNKNOWN whether Mists installs an override. Without a record, resolve qualities 0–8 in order from the GlobalColor rows `ITEM_POOR_COLOR`, `ITEM_STANDARD_COLOR`, `ITEM_GOOD_COLOR`, `ITEM_SUPERIOR_COLOR`, `ITEM_EPIC_COLOR`, `ITEM_LEGENDARY_COLOR`, `ITEM_ARTIFACT_COLOR`, `ITEM_SCALING_STAT_COLOR`, and `ITEM_WOW_TOKEN_COLOR`.
- [ ] Return red, green, blue and a color string or nil. Missing rows and out-of-range qualities return magenta RGB. VERIFIED (Retail 70688, Forever 70707): default text is `ffff00ff`; a provider record with nil text publishes nil, and empty text remains empty.
- [ ] Wrath has no `ITEM_*_COLOR` constants. Its getter returns the native quality colors, and the string starts with `|c` because `FrameXML/UIParent.lua:583` puts it directly before an item name.
- [ ] INFERRED (answer 177): a table, nil or number in a color global changes nothing, also for the original Mists UIParent consumer.
- [ ] Publish `C_Item.GetItemQualityColor` on Retail, PTR, Mists, Era, Anniversary and Forever; their pinned `Blizzard_APIDocumentationGenerated/ItemDocumentation.lua` declares it at lines 899, 921, 628, 628, 628 and 921 respectively. Wrath's original `FrameXML/UIParent.lua:102` calls the legacy global.

## How it works

- [C API architecture](../lua-api.md)

## Implementation inventory

- `src/c_api/item_quality_color.rs`: shared API and row lookup.
- `src/c_api/item_spell/mod.rs`: registration.

## Tests asserting this spec

- `tests/item_quality_color.rs`: changed globals have no effect, fallback, merchant and Mists UIParent consumers.
- `tests/classic_item_quality_color.rs`: the color of each quality on Wrath, Mists, Era and Anniversary.

## Known gaps (current cycle)

- [ ] VERIFIED (Retail 70688, Forever 70707): ordinary provider index remap is 0,1,2,3,4,5,6,7,7. The ordinary numeric conversion multiplies the byte by a binary32 reciprocal in Retail and divides by binary32 255 in Forever; both widen afterward. The final API return remains UNKNOWN; the simulator projection is INFERRED.
- [ ] Provider membership on Mists and the text formatting of a row remain UNKNOWN.
- [ ] Native behavior for nonnumeric inputs is not established.

## Out of scope

- The separate `ITEM_QUALITY_COLORS` Lua table is not forced to match the getter.
