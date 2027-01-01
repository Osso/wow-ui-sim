# Game-rule frame strata

`C_GameRules.GetGameRuleAsFrameStrata` projects a supplied rule value for the World Map and other consumers. Pinned declarations: Retail `GameRulesDocumentation.lua:143`, PTR `:188`, WowForever `:161`, Mists, Era and Anniversary `:137`; Wrath has no declaration.

## What it must do

- [ ] Read the rule identifier as in [game rule values](game-rule-values.md#rule-identifier); reject invalid and overflowing identifiers.
- [ ] Return one nil for an absent rule. For present integer values 0–9, return WORLD, BACKGROUND, LOW, MEDIUM, HIGH, DIALOG, FULLSCREEN, FULLSCREEN_DIALOG, TOOLTIP and BLIZZARD respectively. Other values return UNKNOWN. The lookup has no type check: a float is compared by its 32 bits, so 1.0 is no BACKGROUND (VERIFIED on Retail and Forever, item 73).
- [ ] The original World Map OnShow applies a supplied known strata and leaves the current strata unchanged for nil or UNKNOWN.

The return selection is based on Retail 70688 post-lookup emulation; other documented profiles use the same supplied-state behavior as a best guess.

## How it works

- [Client profiles](../wiki/systems/client-profiles.md)

## Implementation inventory

- `crates/sim-system/src/c_api/game_rules_strata.rs`: supplied-state projection.
- `src/c_api/c_game_rules.rs`: argument validation and live rule ID lookup.
- `src/c_api/c_game_rules/register.rs`: profile-gated registration.

## Tests asserting this spec

- `tests/blizzard_world_map_loads.rs`: original consumer and supplied values.

## Known gaps (current cycle)

- [ ] A whole number supplied through `A_Admin.SetGameRule` is always an integer, so a stored float 1.0 cannot be supplied.
- [ ] Runtime transitions and notifications are unknown.

## Out of scope

- Server rule installation and mode-specific values.
