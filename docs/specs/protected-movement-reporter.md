# Protected movement reports

Evidence: clean-room 2026-12-20 item 14, Retail 70688 and Forever 70707.

## What it must do

- [ ] A refused protected movement call reports its Lua call-site debug name followed by `()`, not the canonical global binding name.
- [ ] A call through base `pcall`, or a direct call with no debug name, reports `UNKNOWN()`.
- [ ] The four VehicleAim hold verbs use the same name rule where published. A refused input does not change translation or vehicle aim.
- [ ] Do not change the clean-call movement model or other protected-action reporters as part of this diagnostic change.

## Tests

`tests/protected_movement_reporter.rs` observes `ADDON_ACTION_FORBIDDEN` for a named alias, an unnamed direct call, and base `pcall`. The VehicleAim cases (Retail, Forever, Mists) check all four bound hold controls.
