# Mouseover unit

`mouseover` names the unit of the protected unit frame under the pointer. The simulator has no 3D world, so no world unit is under the pointer. Native behavior is marked VERIFIED or INFERRED. Related: [unit existence](unit-exists-state.md).

## What it must do

### Which frame and which unit

- [ ] A frame has a mouseover unit only if it is protected, as `IsProtected` reports (VERIFIED). A plain frame with a `unit` attribute has none. No `Button` type is needed.
- [ ] The unit is the result of vendor `SecureButton_GetModifiedUnit(frame)`, so `unitsuffix`, `useparent-unit` and modified `unit` attributes follow the vendor code. A result of `mouseover` names no unit.
- [ ] A child that takes the pointer does not give the pointer to its parent. The parent counts only if it has the pointer focus itself.
- [ ] A hidden frame, or a frame with a hidden ancestor, has no mouseover unit.
- [ ] `UnitExists`, `UnitName`, `UnitGUID`, `UnitHealth`, `UnitIsUnit`, `UnitClass`, `UnitIsPlayer`, unit auras, `GameTooltip:SetUnit`, `TargetUnit` and casts with a unit read the same unit. Token case does not matter.

### When the unit changes

- [ ] A pointer movement updates the unit in this order: `OnLeave` of the old frame, `OnEnter` of the new frame, unit update.
- [ ] A change of a frame attribute, of the visibility of the focused frame, of a modifier key, or of the unit that the token names, updates the unit at the next tick. An attribute write does not update it. A tick without such a change does not call the vendor function.
- [ ] In the GUI, a focused frame that is hidden loses the focus at the next tick: it gets `OnLeave` if its motion scripts are allowed, and a new hit test at the pointer position can send `OnEnter` to the frame below.

### Macro conditions and casts

- [ ] `[@mouseover,exists]` agrees with `UnitExists("mouseover")`. `[exists]` also agrees for derived units such as `targettarget`.
- [ ] A cast on `mouseover` keeps the unit that was under the pointer at the cast. `UNIT_SPELLCAST_SENT` gives the name of that unit.

### Events

- [ ] A new mouseover unit sends `UPDATE_MOUSEOVER_UNIT` (INFERRED). Frames of the same unit send nothing (INFERRED). The handlers read the new unit.
- [ ] Mists: a change to no unit sends `UPDATE_MOUSEOVER_UNIT` after the old unit is cleared, so `UnitExists("mouseover")` is false in the handler (VERIFIED). Era, Anniversary and Wrath do the same (INFERRED).
- [ ] Retail: a change to no unit sends no `UPDATE_MOUSEOVER_UNIT`. It sends `WORLD_CURSOR_TOOLTIP_UPDATE` with `Enum.WorldCursorAnchorType.None` (INFERRED). PTR and Forever do the same (INFERRED).

## Unknown

- The native order of events when the pointer moves from one unit directly to another on Mists. The simulator sends one `UPDATE_MOUSEOVER_UNIT`.
- The native argument of `WORLD_CURSOR_TOOLTIP_UPDATE` on this path.
- The native conditions for `OnLeave` of a hidden frame. The simulator uses the conditions of a pointer movement.
- Whether a frame that is only implicitly protected has a mouseover unit.
- Whether vehicle state or a CVar change updates the unit natively without a pointer movement.

## Limits

- A vehicle change, a CVar change or a new parent of the frame does not update the unit by itself.
- A frame that is shown again under a resting pointer does not get the focus back before the next pointer movement.
- A headless run has no hit test: a hidden frame keeps the focus and has no unit, and a new `Show` gives the unit again at the next tick.
- `A_Admin.SetMouseOverFrame` sends no `OnEnter` or `OnLeave`.
- Mouse motion propagation does not add the parent to the focus list.
- Without the vendor UI, `SecureButton_GetModifiedUnit` does not exist and no frame has a unit.
- `mouseovertarget` is not supported.
- Unit functions that have no unit model for party members, for example unit stats and `UnitReaction`, have none for `mouseover`.

## Tests

- `tests/mouseover_unit.rs`
- `tests/mouseover_leave_event.rs`
- `crates/sim-gui/src/iced_app/mouse_hover_tests.rs`: `a_pointer_movement_sends_on_leave_on_enter_and_then_the_unit_event`, `a_frame_hidden_under_a_resting_pointer_gives_the_focus_to_the_frame_below`
