# Explicit startup conditions after C namespace factory removal

M1 restores only original-consumer conditions exposed by [factory removal](c-namespace-nil-members.md). All of them read simulator state; [implementation notes](../wiki/systems/c-factory-startup-followup.md) name the scope.

## What it must do

- [x] `C_PaperDollInfo.IsRangedSlotShown()` returns one nonnil boolean on Retail, PTR, Mists, Era, Anniversary and Forever, matching their generated documentation. Era, Anniversary and Forever show the slot; Retail, PTR and Mists do not. `A_Admin.SetRangedSlotShown(shown)` sets it.
- [x] `C_GameRules.IsHardcoreActive()` returns one nonnil boolean on Mists, Era, Anniversary and Forever. It reads game rule 10 (`HardcoreRuleset`); the ID is INFERRED outside Forever.
- [x] Forever `C_DateAndTime.IsDayTime()` returns one nonnil boolean for the original Camelot diel consumer.
- [ ] Forever `A_Admin.SetDayTime(day)` accepts a boolean host observation; an actual transition updates the getter before synchronous `DIEL_CYCLE_CHANGED(day)` (DateAndTimeDocumentation.lua:135–155). The original Camelot minimap indicator changes atlas between day and night. Unsupplied false is the old simulator scenario, not a native default. No civil-time-to-daylight policy is inferred.
- [x] Other unknown namespace members remain nil; Wrath startup remains empty.

## How it works

- [Named conditions and missing backing systems](../wiki/systems/c-factory-startup-followup.md#m1-conditions)

## Implementation inventory

- `src/c_api/c_date_and_time.rs` — Forever day/night observation and transition notification.
- `src/c_api/ranged_slot.rs` — ranged slot.
- `src/c_api/c_game_rules.rs` — Hardcore rule.
- `src/lua_api/workarounds/temporary/game_rules_namespace_fallback.rs` — preserves its unrelated unknown-member diagnostic test.

## Tests asserting this spec

- `tests/cfactory_m1_conditions.rs` — executes active-profile generated documentation and verifies the declared nonnil boolean contract plus unknown-member absence.
- `tests/classic_inspect_panel.rs` — ranged slot of the original inspect window.
- `tests/classic_map_data.rs` — corpse question of a Hardcore realm.

## Known gaps (current cycle)

[Bounded proof and residuals](../wiki/systems/c-factory-startup-followup.md#bounded-proof--2026-10-21) retain four historical pool-cascade rows per Retail/PTR without treating their old source-order hypothesis as a current IsRangedSlotShown failure. New members remain held outside the frozen F0 list.

## Out of scope

Native realm game-rules state, ranged-slot display capability state and an authoritative day/night clock are missing. These defaults must be retired individually when those systems exist. No native-policy inference, vendor edits or arbitrary member factory is authorized.
