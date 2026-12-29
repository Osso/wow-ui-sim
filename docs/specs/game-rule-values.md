# Game rule values

`C_GameRules.IsGameRuleActive` and `GetGameRuleAsFloat` read the supplied rules. Evidence: clean-room item 73 and its addendum, item 76 for the Forever and PTR enums, item 78 B for the PTR rejection, Retail 12.1.5.70688 and Forever 1.60.1.70707. The value rules are VERIFIED on both and INFERRED on the other clients.

## What it must do

### Values

- [ ] A rule is active only with a value: an integer that is not 0, or a float that is not 0.0 and not NaN. A missing rule is not active.
- [ ] `GetGameRuleAsFloat` returns 0 for a missing rule and for each rule that is not an integer, also for a float.
- [ ] It scales an integer by 0.1 for each of `decimalPlaces` in 32-bit floats. `decimalPlaces` defaults to 0 and truncates. A value outside 0 to 4294967295, also NaN, raises on argument 2 (INFERRED: the text).
- [ ] Each eight places use one factor. VERIFIED on Forever: its bits are `0x322bcc79` (1.00000017e-8), not `1e-8` in 32 bits. UNKNOWN on Retail; the model uses `1e-8` there and on the other clients.
- [ ] INFERRED: the simulator callers that need an active rule use the same test: `ReagentsFromBankAllowed`, `C_ActionBar.EnterActionButton` and `C_ActionBar.EnableActionCombatActionRangeCheck`.

### Start values

- [ ] The client has no default list (item 352): each rule at the start is a value of the simulated server.
- [ ] Forever starts with `EncounterJournalDisabled` (42) at 1 and with no other rule. This is an assumption, INFERRED and not proved: the TOC of `Blizzard_EncounterJournal` does not load on Forever, but the Camelot micro menu lists the journal button unless this rule is active. `C_GameRules.IsGameRuleActive(42)` on a real client closes it. `A_Admin.SetGameRule` changes the rule; the micro menu reads it only when it makes its buttons.
- [ ] The other clients start with no rule.

### Rule identifier

- [ ] VERIFIED on Retail, PTR and Forever: numeric strings convert. Another type, nil, a missing argument, a rejected id and an id outside 32 bits are rejected. Fractions truncate: VERIFIED on Retail and Forever, INFERRED on PTR. Retail rejects id 15 too, although `NoMultiboxing` is in its enum.
- [ ] The rejection raises `bad argument #1 to '<name>' (<usage>)`: VERIFIED on PTR and Forever, INFERRED on Retail.
- [ ] A number outside 32 bits, also NaN, raises `integer overflow attempting to store %f`: VERIFIED on PTR; the text is INFERRED on Retail and Forever.
- [ ] VERIFIED on Forever: `Enum.GameRule` has 169 names, with ids in 1 to 255, and the client accepts exactly these ids. `GameRuleMeta` is 169, 1 and 255. Id 38 is `ProfessionsPanelDisabled`, not `SpellbookPanelDisabled`; `NoMultiboxing` does not exist.
- [ ] VERIFIED on PTR 12.1.7.70668: `Enum.GameRule` has 210 names, with ids in 1 to 268, and the client accepts exactly these ids. `GameRuleMeta` is 210, 1 and 268. Id 38 is `ProfessionsPanelDisabled` and id 137 is `TimerunningSeason` (`TimerunningAllowed` on Forever).
- [ ] Retail and the other clients keep the shared list. No list is valid for another client.
- [ ] The other clients keep the lookup by name and read an unknown rule as missing in these two functions.

## How it works

- [Client profiles](../wiki/systems/client-profiles.md)

## Implementation inventory

- `crates/sim-game-rules/src/lib.rs`: activity, scaling, stored bits and start values.
- `crates/sim-game-rules/src/forever_rules.rs`: names and ids of Forever, the one source for the enum and the accepted ids.
- `crates/sim-game-rules/src/ptr_rules.rs`: names and ids of PTR.
- `src/c_api/c_game_rules/native_enum.rs`: publishes the enum of Forever and PTR.
- `src/c_api/c_game_rules.rs`: rule identifier.
- `src/c_api/c_game_rules/queries.rs`: the two queries.

## Tests asserting this spec

- `tests/game_rules.rs`: `game_rule_activity_needs_a_nonzero_value`, `game_rule_float_reads_only_integers_and_scales_them`, `retail_game_rule_queries_convert_or_reject_the_rule_id`, `forever_game_rule_enum_has_the_native_names_and_values`, `ptr_game_rule_enum_has_the_native_names_and_values`, `ptr_game_rule_queries_raise_for_rejected_rule_ids`, `ptr_game_rule_queries_accept_ids_without_an_entry_and_numeric_strings`, `forever_game_rule_queries_follow_the_accepted_rule_ids`, `forever_game_rule_float_uses_the_native_eight_place_factor`
- `tests/game_rules.rs`: `forever_starts_with_the_encounter_journal_disabled_until_the_rule_is_removed`
- `tests/micro_menu.rs`: `forever_micro_menu_starts_without_the_encounter_journal_button`, `forever_micro_buttons_open_their_panels_without_lua_errors`
- `crates/sim-game-rules/src/lib.rs`, `forever_rules.rs`, `ptr_rules.rs`: unit tests

## Known gaps

- [ ] A game-data record can make `GetGameRuleAsFloat` return 0 (VERIFIED; INFERRED: by the rule type). The records are not modeled.
- [ ] UNKNOWN: the Retail factor for eight places, and the rounding order of the scale factors.
- [ ] UNKNOWN: whether the rules from the server include defaults.

## Out of scope

- `GetGameRuleAsInt` and `GetGameRuleAsString`, which the Retail documentation does not declare.
