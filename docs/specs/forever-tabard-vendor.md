# Forever tabard vendor

VERIFIED: `Blizzard_UIPanels_Game/Mainline/TabardFrame.lua:21–58` opens the panel through the original interaction and initializes its model. `FrameAPITabardModelBaseDocumentation.lua:10–97` declares these methods.

## What it must do

- [ ] INFERRED: Forever and Retail open the guild tabard panel and display the supplied emblem pair. The original left and right controls select the adjacent supplied emblem pair.

- [ ] VERIFIED (R88h163): `GetTabardCreationCost` returns one number, 100,000 copper. The guild designer displays that quote and the personal designer hides the cost panel. The host fixture supplies guild/personal mode, save permission and emblem pairs, not the fixed quote.

### Close

- [ ] `CloseTabardCreation()` does nothing without an open frame, also on a second call. VERIFIED: Retail, Forever, PTR and Mists. INFERRED: Wrath, Era and Anniversary.
- [ ] VERIFIED: on Retail, Forever and PTR a real close resets the model and then sends `PLAYER_INTERACTION_MANAGER_FRAME_HIDE(type)`; type is 14 for the guild vendor and 65 for the personal vendor. INFERRED: these clients never send `CLOSE_TABARD_FRAME`.
- [ ] On Mists and Wrath a real close sends `CLOSE_TABARD_FRAME`. INFERRED; the Wrath `FrameXML/TabardFrame.lua:4,37` listens to it, no Mists vendor file does.
- UNKNOWN: the event on Era and Anniversary; the simulator sends none. VERIFIED: on Mists, Era and Anniversary, `Shared/PlayerInteractionFrameManager.lua:89-98,276-289` hides the frame from `PLAYER_INTERACTION_MANAGER_FRAME_HIDE` with type 14 or 65. Known gap: a script that calls `CloseTabardCreation()` there leaves the frame visible.
- The native client clears its state after the event (VERIFIED: Retail, Forever and PTR). The simulator clears it before the event, so that the vendor `OnHide` call sends no second event; native behavior for that nested call is UNKNOWN.

## How it works

- [Original tabard interaction tests](../../tests/retail_visible_ui_audit6.rs)

## Implementation inventory

- `src/lua_api/globals/real/tabard_vendor.rs`: existing shared tabard model and host input.
- `src/lua_api/globals/close_frames.rs`: `CloseTabardCreation`.
- `src/lua_api/globals/create_frame/helpers_shared.rs`: attaches original model methods.

## Tests asserting this spec

- `tests/close_frames.rs::close_tabard_creation_reports_an_open_frame_once`: the close events on each client.
- `tests/forever_visible_ui_15.rs`: original vendor interaction and emblem controls.

## Known gaps (current cycle)

- [ ] UNKNOWN: native palette, authorization and purchase settlement.

## Out of scope

3D model rendering and native tabard purchases.
