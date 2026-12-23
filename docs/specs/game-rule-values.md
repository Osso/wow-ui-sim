# Game rule values

`C_GameRules.IsGameRuleActive` and `GetGameRuleAsFloat` read the supplied rules. Evidence: clean-room item 73 and its addendum, Retail 12.1.5.70688 and Forever 1.60.1.70707. The value rules are VERIFIED on both and INFERRED on the other clients.

## What it must do

### Values

- [ ] A rule is active only with a value: an integer that is not 0, or a float that is not 0.0 and not NaN. A missing rule is not active.
- [ ] `GetGameRuleAsFloat` returns 0 for a missing rule and for each rule that is not an integer, also for a float.
- [ ] It scales an integer by 0.1 for each of `decimalPlaces` in 32-bit floats. `decimalPlaces` defaults to 0 and truncates. A value outside 0 to 4294967295, also NaN, raises on argument 2 (INFERRED: the text).
- [ ] Each eight places use one factor. VERIFIED on Forever: its bits are `0x322bcc79` (1.00000017e-8), not `1e-8` in 32 bits. UNKNOWN on Retail; the model uses `1e-8` there and on the other clients.
- [ ] INFERRED: the simulator callers that need an active rule use the same test: `ReagentsFromBankAllowed`, `C_ActionBar.EnterActionButton` and `C_ActionBar.EnableActionCombatActionRangeCheck`.

### Rule identifier

- [ ] VERIFIED on Retail and Forever: numeric strings convert and fractions truncate. Another type, a rejected id and an id outside 32 bits are rejected. Id 15 (`NoMultiboxing`) is in the enum and is rejected too.
- [ ] The rejection raises on argument 1: VERIFIED on Forever, INFERRED on Retail. INFERRED: the text `bad argument #1 to '<name>' (<usage>)`.
- [ ] VERIFIED on Forever: the client accepts 169 ids in 1 to 255. In 1 to 190 these are the Retail ids and 89, 90, 112, 174, 177, 180, 181 and 182. An accepted id needs no name in `Enum.GameRule`.
- [ ] Retail raises for nil and for a missing argument (INFERRED: the raise).
- [ ] The other clients keep the lookup by name and read an unknown rule as missing in these two functions.

## How it works

- [Client profiles](../wiki/systems/client-profiles.md)

## Implementation inventory

- `crates/sim-game-rules/src/lib.rs`: activity, scaling and stored bits.
- `crates/sim-game-rules/src/forever_rule_ids.rs`: ids that Forever accepts.
- `src/c_api/c_game_rules.rs`: rule identifier.
- `src/c_api/c_game_rules/queries.rs`: the two queries.

## Tests asserting this spec

- `tests/game_rules.rs`: `game_rule_activity_needs_a_nonzero_value`, `game_rule_float_reads_only_integers_and_scales_them`, `retail_game_rule_queries_convert_or_reject_the_rule_id`, `forever_game_rule_queries_follow_the_accepted_rule_ids`, `forever_game_rule_float_uses_the_native_eight_place_factor`
- `crates/sim-game-rules/src/lib.rs`: unit tests

## Known gaps

- [ ] Forever raises for nil and for a missing argument (VERIFIED). `IsGameRuleActive` and `GetGameRuleAsFloat` of the model read them as a missing rule, because its `Enum.GameRule` has no `TrackAchievementsDisabled`, which the vendor achievement UI passes. UNKNOWN: the ids of that rule and of `ProfessionsPanelDisabled`.
- [ ] A game-data record can make `GetGameRuleAsFloat` return 0 (VERIFIED; INFERRED: by the rule type). The records are not modeled.
- [ ] UNKNOWN: the Retail factor for eight places, and the rounding order of the scale factors.
- [ ] UNKNOWN: whether the rules from the server include defaults.

## Out of scope

- `GetGameRuleAsInt` and `GetGameRuleAsString`, which the Retail documentation does not declare.
