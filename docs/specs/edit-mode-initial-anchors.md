# Edit Mode startup layout

The vendor manager applies the active Edit Mode layout on `EDIT_MODE_LAYOUTS_UPDATED`. The simulator supplies `C_EditMode` data and the event, writes no layout itself and does not change the source of `EditModeManager.lua`.

## What it must do

- [ ] `EditModeManagerFrameMixin:UpdateLayoutInfo` runs to its end at startup on Retail, PTR, Forever, Mists, Era and Anniversary.
- [ ] `EnterEditMode`, `ExitEditMode`, `ApplySystemAnchor`, `SetPoint` and the right action bar limits stay the vendor functions.
- [ ] An earlier MicroMenu callback reads a QueueStatus button that has an initial anchor, and the saved QueueStatus anchor stays.
- [ ] A status tracking bar with a saved place stays shown there. The layout record has no `hidden` field for any system (VERIFIED native on Retail, Forever and Mists).
- [ ] A change made in Edit Mode is live after save, exit and restart.
- [ ] `UPDATE_SHAPESHIFT_FORMS` comes once after `PLAYER_ENTERING_WORLD`, only for a character with forms, and not after a UI reload.
- [ ] Mists: no simulator step changes the stance bar. With the layouts before world entry, the vendor code gives padding 2 (width 94).

## How it works

- `src/startup.rs` sends the event; `src/lua_api/workarounds_editmode.rs` runs the vendor anchor broadcast again after a screen size change.
- Mists login order (VERIFIED native): `EDIT_MODE_LAYOUTS_UPDATED`, `PLAYER_LOGIN`, `PLAYER_ENTERING_WORLD`. VERIFIED native (Mists, Retail): then `SPELLS_CHANGED` and `UPDATE_SHAPESHIFT_FORMS`, the latter only for a changed form list. INFERRED on the other clients. The simulator sends no login `SPELLS_CHANGED`. INFERRED: in this order a character in no form keeps padding 2; the native client also has a late layout event, after `PLAYER_ENTERING_WORLD`, which the simulator does not model.
- [Edit Mode investigation](../wiki/investigations/editmode-layout.md), [layout system](../layout-system.md).

## Tests asserting this spec

- `tests/edit_mode_restart.rs`: vendor functions, Edit Mode session, restart with saved layouts, stance bar.
- `tests/editmode_initial_anchors.rs`: MicroMenu and QueueStatus order on Forever.
- `tests/focus_frame_scale.rs`: scale of the focus frame.
- `crates/sim-edit-mode/src/decode/tests.rs`: no `hidden` field.

## Known gaps (current cycle)

- [ ] These tests wait for their first build.
- [ ] A frame that a saved layout anchors to itself gets no place, as the vendor `SetPoint` leaves it. The native result is not checked.
