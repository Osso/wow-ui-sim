# Forever Self-Found Allowance

`C_GameRules.IsSelfFoundAllowed` reports the Forever self-found capability from numeric game rule 22.

## What it must do

- [x] Forever registers `C_GameRules.IsSelfFoundAllowed` and returns exactly one Boolean value.
- [x] A missing rule-22 entry returns `false`.
- [x] VERIFIED (R88ej): a present integer or float rule-22 value returns `true` only when it is nonzero and, for floats, not NaN.

## How it works

- [C API and Lua API architecture](../lua-api.md)
- [Game-rule data flow](../wiki/systems/game-rules.md)

## Implementation inventory

- `src/c_api/c_game_rules.rs`: resolves rule 22 against the live enum and queries its activation.
- `src/c_api/c_game_rules/register.rs`: installs the Forever query on `C_GameRules`.
- `crates/sim-game-rules/src/lib.rs`: stores rule values and evaluates numeric activation.

## Tests asserting this spec

- `tests/game_rules.rs::forever_self_found_allowed_uses_rule_22_and_defaults_false`

## Known gaps (current cycle)

- [ ] The normal-realm rule-22 value depends on server-populated rule state and is unknown.

## Out of scope

- The PTR `game_rules.self_found_allowed` Boolean remains separate from `rules[GameRuleKey::Id(22)]`; this change does not synchronize or unify those stores.
