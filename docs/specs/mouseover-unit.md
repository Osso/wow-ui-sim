# Mouseover unit

`mouseover` names the unit of the unit frame under the pointer. The simulator has no 3D world, so no world unit is under the pointer. Native behavior that the vendor sources do not show is marked INFERRED. No native-client parity is claimed. Related: [unit existence](unit-exists-state.md).

## What it must do

### Resolution

- [ ] The unit of a frame under the pointer is its `unit` attribute. A frame without the attribute takes the unit of its parent only if it has `useparent-unit` or `useparent*`, the rule of vendor `SecureButton_GetModifiedAttribute`.
- [ ] `mouseover` has no unit when the pointer is over no frame, over a frame without a unit, or over a frame that is hidden or has a hidden ancestor.
- [ ] A change of the frame's unit, or a new `Show` of the frame, applies at the next read without a pointer movement.
- [ ] A derived unit of a frame, for example `targettarget`, resolves as that token resolves.
- [ ] `UnitExists`, `UnitName`, `UnitGUID`, `UnitHealth`, `UnitIsUnit`, `UnitClass`, `UnitIsPlayer`, unit auras, `GameTooltip:SetUnit`, `TargetUnit` and casts with a unit read the same unit. Token case does not matter.

### Macro conditions and casts

- [ ] `[@mouseover,exists]` agrees with `UnitExists("mouseover")`. `[exists]` also agrees for derived units such as `targettarget`.
- [ ] A cast on `mouseover` keeps the unit that was under the pointer at the cast. `UNIT_SPELLCAST_SENT` gives the name of that unit.

### Event (INFERRED)

- [ ] `UPDATE_MOUSEOVER_UNIT` is sent when a pointer movement changes the unit for which `UnitExists("mouseover")` is true, on enter and on leave. The handlers read the new unit. It is sent before `OnLeave` and `OnEnter`.
- [ ] No event is sent when the pointer moves between frames of one unit.

## Limits

- A frame that hides, or changes its unit, under a pointer that does not move sends no event.
- The frame below a hidden frame gets the pointer only at the next pointer movement.
- `unitsuffix` and modified `unit` attributes are not read.
- `mouseovertarget` is not supported.
- Unit functions that have no unit model for party members, for example unit stats and `UnitReaction`, have none for `mouseover`.

## Tests

- `tests/mouseover_unit.rs`
- `crates/sim-gui/src/iced_app/mouse_hover_tests.rs`: `pointer_movement_moves_the_mouseover_unit_and_sends_its_event`
