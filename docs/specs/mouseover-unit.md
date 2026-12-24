# Mouseover unit

`mouseover` names the unit of the protected unit frame under the pointer. The simulator has no 3D world, so no world unit is under the pointer. Native behavior is marked VERIFIED (Retail 12.1.5 and Mists Classic 5.5.4 client code) or INFERRED. Related: [unit existence](unit-exists-state.md).

## What it must do

### Which frame and which unit

- [ ] A frame has a mouseover unit only if it is explicitly protected: the second result of `IsProtected` is true (VERIFIED). A plain frame with a `unit` attribute has none, also when a protected child protects it implicitly. No `Button` type is needed.
- [ ] The vendor unit frames are explicitly protected through `SecureFrameTemplate` (`protected="true"`).
- [ ] The unit is the result of vendor `SecureButton_GetModifiedUnit(frame)`, so `unitsuffix`, `useparent-unit` and modified `unit` attributes follow the vendor code. A result of `mouseover` names no unit.
- [ ] A child that takes the pointer does not give the pointer to its parent. The parent counts only if it has the pointer focus itself.
- [ ] A hidden frame, or a frame with a hidden ancestor, has no mouseover unit.
- [ ] `UnitExists`, `UnitName`, `UnitGUID`, `UnitHealth`, `UnitIsUnit`, `UnitClass`, `UnitIsPlayer`, unit auras, `GameTooltip:SetUnit`, `TargetUnit` and casts with a unit read the same unit. Token case does not matter.

### When the unit changes

- [ ] A pointer movement updates the unit in this order: `OnLeave` of the old frame, `OnEnter` of the new frame, unit update. `mouseover` is the old unit in both scripts (INFERRED).
- [ ] Each tick reads the unit again while a visible, explicitly protected frame has the focus (VERIFIED). A new attribute value, modifier key, vehicle state, CVar or parent needs no movement (INFERRED). An attribute write does not update the unit. A tick without such a focus and without a stored unit does not call the vendor function.

### Pointer focus of hidden and shown frames

- [ ] A focused frame that stops being visible leaves the focus at once. It gets `OnLeave(false)` before its `OnHide`, and a child gets it before the `OnHide` of the child and of the parent (VERIFIED). A disabled button without `SetMotionScriptsWhileDisabled` gets no `OnLeave` (INFERRED). This also applies without the GUI.
- [ ] Another frame gets the focus only with the next hit test (INFERRED). A shown frame with mouse input marks the focus for a new hit test (VERIFIED). The GUI makes one at the saved pointer position in the next update if a frame with mouse input was shown or hidden, and sends `OnEnter(false)` (INFERRED). Many changes in one update cause one hit test. A change without mouse input causes none.
- [ ] A pointer movement sends `OnLeave(true)` and `OnEnter(true)` (INFERRED).

### Macro conditions and casts

- [ ] `[@mouseover,exists]` agrees with `UnitExists("mouseover")`. `[exists]` also agrees for derived units such as `targettarget`.
- [ ] A cast on `mouseover` keeps the unit that was under the pointer at the cast. `UNIT_SPELLCAST_SENT` gives the name of that unit.

### Events

- [ ] A new mouseover unit sends `UPDATE_MOUSEOVER_UNIT`. Two frames of the same GUID send nothing (VERIFIED). The handlers read the new unit.
- [ ] Retail: before the old unit is cleared, `WORLD_CURSOR_TOOLTIP_UPDATE` is sent with the number 0 (VERIFIED). `mouseover` is still the old unit in the handler. A direct change from one unit to another then sends `UPDATE_MOUSEOVER_UNIT` with the new unit (INFERRED sequence). A change to no unit sends the first event only. PTR and Forever do the same (INFERRED).
- [ ] Mists: the old unit is cleared, then `UPDATE_MOUSEOVER_UNIT` is sent, so `UnitExists("mouseover")` is false in the handler (VERIFIED). A direct change then sends `UPDATE_MOUSEOVER_UNIT` with the new unit (INFERRED sequence). Era, Anniversary and Wrath do the same (INFERRED).

## Limits

- `mouseover` follows the unit token of the frame. If the token names another unit, for example `target` after a new target, `mouseover` gives the new unit at once, also in the Retail clear event. The events come at the next tick.
- The focus list has one frame. Mouse motion propagation does not add the parent, so no second frame can supply the unit.
- A frame that only moves or gets mouse input under a resting pointer does not get the focus before the next movement.
- `A_Admin.SetMouseOverFrame` sends no `OnEnter` or `OnLeave`.
- `IsProtected` gives the explicit bit as both results: an implicitly protected frame reads as not protected.
- Without the vendor UI, `SecureButton_GetModifiedUnit` does not exist and no frame has a unit.
- `mouseovertarget` is not supported.
- Unit functions that have no unit model for party members, for example unit stats and `UnitReaction`, have none for `mouseover`.

## Tests

- `tests/mouseover_unit.rs`
- `tests/mouseover_leave_event.rs`
- `tests/pointer_focus_hidden.rs`
- `crates/sim-gui/src/iced_app/mouse_hover_tests.rs`: pointer movement order, hidden frame and shown frame under a resting pointer
