# Item quality colors

The item quality color API resolves named color globals at call time. The implementation is in `src/c_api/item_quality_color.rs`.

## What it must do

- [ ] Resolve qualities 0–8 in order from `ITEM_POOR_COLOR`, `ITEM_STANDARD_COLOR`, `ITEM_GOOD_COLOR`, `ITEM_SUPERIOR_COLOR`, `ITEM_EPIC_COLOR`, `ITEM_LEGENDARY_COLOR`, `ITEM_ARTIFACT_COLOR`, `ITEM_SCALING_STAT_COLOR`, and `ITEM_WOW_TOKEN_COLOR`.
- [ ] Return red, green, blue and a color string or nil. Missing named colors and out-of-range qualities return magenta RGB. VERIFIED (Retail 70688, Forever 70707): default text is `ffff00ff`; a provider record with nil text publishes nil, and empty text remains empty.
- [ ] Give the named globals their GlobalColor row values on Wrath, Mists, Era and Anniversary (INFERRED: equal to the Retail rows). On Wrath the color string starts with `|c`, because `FrameXML/UIParent.lua:583` puts it directly before an item name.
- [ ] Make changes to the named globals visible to the original Mists UIParent consumer.
- [ ] Publish `C_Item.GetItemQualityColor` on Retail, PTR, Mists, Era, Anniversary and Forever; their pinned `Blizzard_APIDocumentationGenerated/ItemDocumentation.lua` declares it at lines 899, 921, 628, 628, 628 and 921 respectively. Wrath's original `FrameXML/UIParent.lua:102` calls the legacy global.

## How it works

- [C API architecture](../lua-api.md)

## Implementation inventory

- `src/c_api/item_quality_color.rs`: shared API and global lookup.
- `src/c_api/item_spell/mod.rs`: registration.

## Tests asserting this spec

- `tests/item_quality_color.rs`: mutable globals, token, fallback and Mists UIParent consumer.
- `tests/classic_item_quality_color.rs`: the color of each quality and its named global on the four Classic clients.

## Known gaps (current cycle)

- [ ] VERIFIED (Retail 70688, Forever 70707): ordinary provider index remap is 0,1,2,3,4,5,6,7,7. The ordinary numeric conversion multiplies the byte by a binary32 reciprocal in Retail and divides by binary32 255 in Forever; both widen afterward. The final API return remains UNKNOWN; the simulator projection is INFERRED.
- [ ] The simulator uses its existing named-global resolver and color-override records. Native behavior of the resolver for mutable Lua globals, provider membership and named text formatting remains UNKNOWN.
- [ ] Native behavior for nonnumeric inputs and malformed color globals is not established.

## Out of scope

- The separate `ITEM_QUALITY_COLORS` Lua table is not forced to match the getter.
