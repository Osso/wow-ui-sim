# Edit Mode startup layout

The vendor manager applies the active Edit Mode layout on `EDIT_MODE_LAYOUTS_UPDATED`. The simulator supplies `C_EditMode` data and the event, writes no layout itself and does not change the source of `EditModeManager.lua`.

## What it must do

- [ ] `EditModeManagerFrameMixin:UpdateLayoutInfo` runs to its end at startup on Retail, PTR, Forever, Mists, Era and Anniversary.
- [ ] `EnterEditMode`, `ExitEditMode`, `ApplySystemAnchor`, `SetPoint` and the right action bar limits stay the vendor functions.
- [ ] An earlier MicroMenu callback reads a QueueStatus button that has an initial anchor, and the saved QueueStatus anchor stays.
- [ ] A status tracking bar with a saved place stays shown there. The layout record has no `hidden` field for any system (VERIFIED native on Retail, Forever and Mists).
- [ ] A change made in Edit Mode is live after save, exit and restart.
- [ ] Mists, Era, Anniversary: after login the stance bar has the padding of the default layout (width 104 with three forms) and its flyout opens upwards.

## How it works

- `src/startup.rs` sends the event; `src/lua_api/workarounds_editmode.rs` runs the vendor anchor broadcast again after a screen size change.
- Mists login order (VERIFIED native): `EDIT_MODE_LAYOUTS_UPDATED`, `PLAYER_LOGIN`, `PLAYER_ENTERING_WORLD`. INFERRED: on Mists, Era and Anniversary `UPDATE_SHAPESHIFT_FORMS` comes before the layouts, because the vendor `StanceBar` needs `numForms` at that event (`StanceBarOverrides.lua:14`). Retail, PTR and Forever do not read it there, and Wrath sends no layouts; the simulator sends no forms event at their startup.
- [Edit Mode investigation](../wiki/investigations/editmode-layout.md), [layout system](../layout-system.md).

## Tests asserting this spec

- `tests/edit_mode_restart.rs`: vendor functions, Edit Mode session, restart with saved layouts, stance bar.
- `tests/editmode_initial_anchors.rs`: MicroMenu and QueueStatus order on Forever.
- `tests/focus_frame_scale.rs`: scale of the focus frame.
- `crates/sim-edit-mode/src/decode/tests.rs`: no `hidden` field.

## Known gaps (current cycle)

- [ ] These tests wait for their first build.
- [ ] A frame that a saved layout anchors to itself gets no place, as the vendor `SetPoint` leaves it. The native result is not checked.
