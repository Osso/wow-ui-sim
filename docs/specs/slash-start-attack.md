# Slash Start Attack

VERIFIED: `PlayerScriptDocumentation.lua:1583` (Retail) and `:1817` (Forever) declare `StartAttack(name, exactMatch)`. The selected `Blizzard_ChatFrameBase/Shared/SlashCommands.lua` routes `/startattack` to it at Retail `:353` and Forever `:354`.

## What it must do

- [ ] INFERRED: A live hostile unit token or modeled hostile name starts the same attack marker as `AttackTarget` and records its resolved recipient without changing the selected unit. A self or unresolved target does not start an attack. The existing `StopAttack` command clears the marker.

## How it works

- [Target selection history](target-selection-history.md)

## Implementation inventory

- `src/lua_api/globals/combat_verbs.rs` engages the existing attack state.
- `src/lua_api/globals/targeting_verbs.rs` resolves unit tokens and selects the target.

## Tests asserting this spec

- `tests/visible_ui_slash.rs::original_startattack_addresses_both_requested_enemies`

## Known gaps (current cycle)

- [ ] UNKNOWN: Native exact/partial priority, bare `enemy1` resolution, selection change, same-target repeats and range rules (R88h174). `enemy1` is an explicit simulator fixture token, not a native claim.

## Out of scope

Physical swing scheduling and server combat timing.
