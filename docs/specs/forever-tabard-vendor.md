# Forever tabard vendor

VERIFIED: `Blizzard_UIPanels_Game/Mainline/TabardFrame.lua:21–58` opens the panel through the original interaction and initializes its model. `FrameAPITabardModelBaseDocumentation.lua:10–97` declares these methods.

## What it must do

- [ ] INFERRED: Forever and Retail open the guild tabard panel and display the supplied emblem pair. The original left and right controls select the adjacent supplied emblem pair.

- [ ] VERIFIED (R88h163): `GetTabardCreationCost` returns one number, 100,000 copper. The guild designer displays that quote and the personal designer hides the cost panel. The host fixture supplies guild/personal mode, save permission and emblem pairs, not the fixed quote.

## How it works

- [Original tabard interaction tests](../../tests/retail_visible_ui_audit6.rs)

## Implementation inventory

- `src/lua_api/globals/real/tabard_vendor.rs`: existing shared tabard model and host input.
- `src/lua_api/globals/create_frame/helpers_shared.rs`: attaches original model methods.

## Tests asserting this spec

- `tests/forever_visible_ui_15.rs`: original vendor interaction and emblem controls.

## Known gaps (current cycle)

- [ ] UNKNOWN: native palette, authorization and purchase settlement.

## Out of scope

3D model rendering and native tabard purchases.
