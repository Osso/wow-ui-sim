# Edit Mode startup layout

The vendor manager applies the active Edit Mode layout on `EDIT_MODE_LAYOUTS_UPDATED`. The simulator supplies `C_EditMode` data and the event, writes no layout itself and does not change the source of `EditModeManager.lua`.

## What it must do

- [ ] `EditModeManagerFrameMixin:UpdateLayoutInfo` runs to its end at startup on Retail, PTR, Forever, Mists, Era and Anniversary.
- [ ] `EnterEditMode`, `ExitEditMode`, `ApplySystemAnchor`, `SetPoint` and the right action bar limits stay the vendor functions.
- [ ] An earlier MicroMenu callback reads a QueueStatus button that has an initial anchor, and the saved QueueStatus anchor stays.
- [ ] A status tracking bar with a saved place stays shown there. The layout record has no `hidden` field for any system (VERIFIED native on Retail, Forever and Mists).
- [ ] A change made in Edit Mode is live after save, exit and restart.
- [ ] Every frame that registered `PLAYER_ENTERING_WORLD` gets it, `ActionBarController` and `ActionBarButtonEventsFrame` too: the vendor code reads the forms there (`ActionBarController_UpdateAll`).
- [ ] `UPDATE_SHAPESHIFT_FORMS` comes once after `PLAYER_ENTERING_WORLD`, only for a character with forms, and not after a UI reload.
- [ ] Mists: the first layouts come after `PLAYER_ENTERING_WORLD`. The start reports no Lua error, and the vendor code gives the stance bar the padding of the layout (width 104, flyout up).

## How it works

- `src/startup.rs` sends the event; `src/lua_api/workarounds_editmode.rs` runs the vendor anchor broadcast again after a screen size change.
- Mists login order: `PLAYER_LOGIN`, `PLAYER_ENTERING_WORLD`, `EDIT_MODE_LAYOUTS_UPDATED`. VERIFIED native (clean room answer 594): this order when an account cache arrives after world entry; with both caches ready, the layouts come before `PLAYER_LOGIN`. UNKNOWN which is usual. INFERRED: the late one, because in the early order `StanceBarOverrides.lua:14` fails for a character with forms that is in no form. INFERRED: a UI reload keeps the caches and the early order, so that error can come there.
- VERIFIED native (Mists, Retail): after `PLAYER_ENTERING_WORLD` come `SPELLS_CHANGED` and `UPDATE_SHAPESHIFT_FORMS`, the latter only for a changed form list. INFERRED on the other clients. The simulator sends no login `SPELLS_CHANGED`.
- Gap: `C_EditMode.SetActiveLayout` in a Mists `PLAYER_LOGIN` or `PLAYER_ENTERING_WORLD` handler publishes at once; the native client waits for the caches.
- [Edit Mode investigation](../wiki/investigations/editmode-layout.md), [layout system](../layout-system.md).

## Tests asserting this spec

- `tests/edit_mode_restart.rs`: vendor functions, Edit Mode session, restart with saved layouts, stance bar.
- `tests/editmode_initial_anchors.rs`: MicroMenu and QueueStatus order on Forever.
- `tests/focus_frame_scale.rs`: scale of the focus frame.
- `crates/sim-edit-mode/src/decode/tests.rs`: no `hidden` field.

## Known gaps (current cycle)

- [ ] These tests wait for their first build.
- [ ] A frame that a saved layout anchors to itself gets no place, as the vendor `SetPoint` leaves it. The native result is not checked.
