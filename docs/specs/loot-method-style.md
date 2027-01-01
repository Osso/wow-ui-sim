# Loot method style

`C_PartyInfo.GetLootMethodStyle()` reports the active loot-style rule from `C_GameRules`. The simulator reads the supplied `GameRulesState`; see the [Lua API system](../wiki/systems/lua-api.md).

## What it must do

- [ ] Return exactly one numeric value. Ignore extra arguments.
- [ ] Read `Enum.GameRule.LootMethodStyle` (rule 157), with 0 (`Mainline`) when the rule is absent. Forever starts with 1 (`Vanilla`): VERIFIED on a live client, see [game rule values](game-rule-values.md).
- [ ] Return the supplied rule value independently of group membership and the selected loot method; `SetLootMethod` does not change it.
- [ ] When the rule collection changes, callers can re-read the getter on `GAME_RULES_CHANGED`; there is no loot-style-specific event.
- [ ] On Forever the style limits `GetAvailableLootMethods`, `IsLootMethodAvailable` and `SetLootMethod`: Vanilla (1) allows methods 0 to 4, Mainline (0) allows Personal (5), and another value allows none. VERIFIED (clean room answer 403). INFERRED: a refused `SetLootMethod` returns false and changes nothing.
- [ ] The other clients keep methods 0 to 4 as available, and `SetLootMethod` does not read the style there.
- [ ] Use the same rule lookup on Retail and PTR 12.1.7.

## How it works

- [Lua API system](../wiki/systems/lua-api.md)

## Implementation inventory

- `crates/sim-items/src/c_api/c_party_info/loot_method.rs`: registers `C_PartyInfo.GetLootMethodStyle` and the setter.
- `src/c_api/c_party_info.rs`: reads the rule and the available methods.
- `crates/sim-game-rules/src/lib.rs`: the rule value.

## Tests asserting this spec

- `tests/party_loot_method.rs::loot_method_style_reads_rule_157_and_ignores_loot_method`
- `tests/party_loot_method.rs::ptr_loot_method_style_rereads_rule_157_on_game_rules_changed`
- `tests/forever_supplied_queries.rs::loot_methods_follow_the_loot_style`

## Known gaps (current cycle)

- [ ] Under Mainline, Forever also allows Masterlooter in some conditions. UNKNOWN: which conditions.
- [ ] UNKNOWN: whether PTR limits the methods by its style.
- [ ] Server-provided rule values in live sessions are not modeled; the simulator uses only supplied state and the absent-rule default.

## Out of scope

- Producing `GAME_RULES_CHANGED` when external code replaces the game-rule collection.
- Native behavior for server rule installation and group/session transitions.
