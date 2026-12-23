# Game rule values

`C_GameRules.IsGameRuleActive` and `GetGameRuleAsFloat` read the supplied rules. Evidence: clean-room item 73, Retail 12.1.5.70688 and Forever 1.60.1.70707. The value rules are VERIFIED on both and INFERRED on the other clients.

## What it must do

### Values

- [ ] A rule is active only with a value: an integer that is not 0, or a float that is not 0.0 and not NaN. A missing rule is not active.
- [ ] `GetGameRuleAsFloat` returns 0 for a missing rule and for each rule that is not an integer, also for a float.
- [ ] It scales an integer by 0.1 for each of `decimalPlaces` in 32-bit floats. `decimalPlaces` defaults to 0 and truncates. A negative or non-finite value is rejected; INFERRED: the rejection raises.
- [ ] INFERRED: the simulator callers that need an active rule use the same test: `ReagentsFromBankAllowed`, `C_ActionBar.EnterActionButton` and `C_ActionBar.EnableActionCombatActionRangeCheck`.

### Rule identifier

- [ ] VERIFIED on Retail: numeric strings convert and fractions truncate. Nil, a missing argument, another type, an unknown id and an id outside 32 bits raise. Id 15 (`NoMultiboxing`) is in the enum and raises too.
- [ ] The other clients keep the lookup by name and read an unknown rule as missing in these two functions.

## How it works

- [Client profiles](../wiki/systems/client-profiles.md)

## Implementation inventory

- `crates/sim-game-rules/src/lib.rs`: activity, scaling and stored bits.
- `src/c_api/c_game_rules.rs`: rule identifier.
- `src/c_api/c_game_rules/queries.rs`: the two queries.

## Tests asserting this spec

- `tests/game_rules.rs`: `game_rule_activity_needs_a_nonzero_value`, `game_rule_float_reads_only_integers_and_scales_them`, `retail_game_rule_queries_convert_or_reject_the_rule_id`
- `crates/sim-game-rules/src/lib.rs`: unit tests

## Known gaps

- [ ] Forever accepts ids in 1..255; UNKNOWN: which ones, and whether a rejected id or nil raises. VERIFIED there: a numeric string converts. The model looks it up as a name.
- [ ] A game-data record can make `GetGameRuleAsFloat` return 0 (VERIFIED; INFERRED: by the rule type). The records are not modeled.
- [ ] UNKNOWN: the upper bound of `decimalPlaces`, the rounding order of the scale factors and the exact error texts.
- [ ] UNKNOWN: whether the rules from the server include defaults.

## Out of scope

- `GetGameRuleAsInt` and `GetGameRuleAsString`, which the Retail documentation does not declare.
