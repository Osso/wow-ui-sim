# Forever tabard vendor

VERIFIED: `Blizzard_UIPanels_Game/Mainline/TabardFrame.lua:21–58` opens the panel through the original interaction and initializes its model. `FrameAPITabardModelBaseDocumentation.lua:10–97` declares these methods.

## What it must do

- [ ] INFERRED: Forever and Retail open the guild tabard panel and display the supplied emblem pair. The original left and right controls select the adjacent supplied emblem pair.

- [ ] VERIFIED: on Mists the native `TabardModel` has the methods that `Classic/TabardFrame.lua:17-30,57-75` calls; the lists of Era and Anniversary have them too. INFERRED: `TabardFrame_Open()` opens the window on these clients as on Retail. The model without supplied emblems shows none. On Wrath the event `OPEN_TABARD_FRAME` opens the window (VERIFIED: `FrameXML/TabardFrame.lua:24-35`); INFERRED: its model has the same methods.

- [ ] VERIFIED (R88h163): `GetTabardCreationCost` returns one number, 100,000 copper, on Retail and Forever. INFERRED: the same on Mists, Era, Anniversary and Wrath. The guild designer displays that quote and the personal designer hides the cost panel. The host fixture supplies guild/personal mode, save permission and emblem pairs, not the fixed quote.

- [ ] `TabardModel:Save()` does nothing without the save permission. With it a guild tabard sends `TABARD_SAVE_PENDING`; a player without a guild gets the error `ERR_GUILDEMBLEM_NOGUILD` instead, and a personal tabard sends neither (VERIFIED, answer 651m). No guild server answers here, so nothing is saved. Wrath has the same method, because the Accept button calls it.
- [ ] INFERRED: `GetUpperEmblemFile` and `GetLowerEmblemFile` return the file IDs of the selected emblem, or 0. The background and border files are 0, because the native palettes are unknown.

### Close

- [ ] `CloseTabardCreation()` does nothing without an open frame, also on a second call. VERIFIED: Retail, Forever, PTR and Mists. INFERRED: Wrath, Era and Anniversary.
- [ ] VERIFIED: on Retail, Forever, PTR and Mists (clean room request 109) a real close sends one `PLAYER_INTERACTION_MANAGER_FRAME_HIDE(type)`; type is 14 for the guild vendor and 65 for the personal vendor. INFERRED: these clients never send `CLOSE_TABARD_FRAME`.
- [ ] INFERRED: on Era and Anniversary the event is the same, because `Shared/PlayerInteractionFrameManager.lua:89-98,276-289` closes the frame from it. On Wrath a real close sends `CLOSE_TABARD_FRAME`; `FrameXML/TabardFrame.lua:4,37` listens to it.
- Not modeled: with the CVar `enableImmersiveInteractions`, Mists sends `IMMERSIVE_INTERACTION_END` without arguments before the hide event (VERIFIED).
- The native client clears its state after the event (VERIFIED: Retail, Forever, PTR and Mists). The simulator clears it before the event, so that the vendor `OnHide` call sends no second event; native behavior for that nested call is UNKNOWN.

## How it works

- [Original tabard interaction tests](../../tests/retail_visible_ui_audit6.rs)

## Implementation inventory

- `src/lua_api/globals/real/tabard_vendor.rs`: existing shared tabard model and host input.
- `crates/sim-system/src/lua_api/globals/close_frames.rs`: `CloseTabardCreation`.
- `src/lua_api/globals/create_frame/helpers_shared.rs`: attaches original model methods.

## Tests asserting this spec

- `tests/close_frames.rs::close_tabard_creation_reports_an_open_frame_once`: the close events on each client.
- `tests/close_frames.rs::close_tabard_creation_reports_the_supplied_vendor_type`: both types on each client.
- `tests/wrath_world_trade/tabard.rs`: the Wrath window opened by its event, its emblems and its close.
- `tests/forever_visible_ui_15.rs`: original vendor interaction and emblem controls.
- `tests/classic_player_dialogs.rs`: the stock window of Mists, Era and Anniversary, with and without a supplied vendor.

## Known gaps (current cycle)

- [ ] UNKNOWN: native palette, authorization and purchase settlement.

## Out of scope

3D model rendering and native tabard purchases.
