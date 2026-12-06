# Forever gamepad targeting

VERIFIED: Forever `GamepadTargetingDocumentation.lua:11,20,24` declares Disable (boolean), Enable and SetFilter (no returns). The Camelot-only `Blizzard_GamepadTargeting.toc` selects `TargetLogic.lua`, which calls all three at lines 134–167.

## Contract

- [x] INFERRED: SetFilter stores a documented filter. Enable starts an active session without a prior selection. `A_Admin.ObserveGamepadTargetSelection(filter)` records a supplied selection only while active and matching the filter (All accepts either).
- [x] INFERRED: Disable ends the session, returns whether a selection occurred, and discards that selection. Original targeting logic cycles only when the modifier was unused and no matching selection occurred.

## Inventory

- `src/c_api/scenario_observations/gamepad_targeting.rs`: targeting session.
- `tests/gamepad_mapped_state.rs::original_gamepad_targeting_uses_filtered_selection`: original consumer with two filters and matching/nonmatching observations.

## Unknown

Native target selection, hardware processing, and exact selection persistence are UNKNOWN; no native entity search or device behavior is claimed.
