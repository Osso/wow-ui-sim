# Forever loot roll refresh

VERIFIED declaration: Forever `LootDocumentation.lua:11–23`.

## What it must do

- [ ] INFERRED: `C_Loot.GetLootRollDuration(id)` reads the supplied roll duration in milliseconds, or nil for an absent ID.
- [x] Original GroupLootContainer interface transition restores both cards with their distinct original timer maxima.

## Implementation inventory

- `crates/sim-items/src/c_api/c_loot.rs`: reads the existing active roll model.

## Tests asserting this spec

- `tests/forever_visible_ui_13.rs`: `original_loot_roll_transition_restores_distinct_cards`.

## Out of scope

- UNKNOWN: native expired-roll policy and physical controller hotplug timing.
