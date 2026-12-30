# Names in protected call reports

Evidence: clean-room 2026-12-20 item 14 (movement, Retail 70688 and Forever 70707), answers 432 and 455 (one name rule for all reports; Retail, PTR, Forever and Mists). Era, Anniversary and Wrath are INFERRED.

## What it must do

- [ ] A refused protected call reports the Lua debug name of the call followed by `()`, not the registered name: `C_Map.OpenWorldMap(1)` reports `OpenWorldMap()`, an alias reports the alias.
- [ ] A call through base `pcall`, or a direct call with no debug name, reports `UNKNOWN()`.
- [ ] The four VehicleAim hold verbs use the same name rule where published. A refused input does not change translation or vehicle aim.
- [ ] A tail call (`return TargetUnit(unit)`) reports the same name as a normal call.

## Tests

`tests/protected_movement_reporter.rs` observes `ADDON_ACTION_FORBIDDEN` for a named alias, a tail call, an unnamed direct call, and base `pcall`, for movement and `CameraOrSelectOrMoveStart`. The VehicleAim cases (Retail, Forever, Mists) check all four bound hold controls.
