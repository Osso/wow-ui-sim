# Trading Post, Traveler's Log and tutorials tab

`C_PlayerInfo.IsTradingPostAvailable`, `IsTravelersLogAvailable` and `IsTutorialsTabAvailable` decide the tabs of the stock Encounter Journal (`GameRulesUtil.lua:107,131`, `Blizzard_EncounterJournal.lua:862,888`).

## What it must do

- [x] The functions exist on Retail, PTR and Forever only, as in the native name lists of the clients. VERIFIED (answer 656, Q6) for the decisions: a world state expression for the Trading Post, and a set of player conditions for the other two: 29 for the Traveler's Log, 37 for the tutorials. A set that does not exist passes.
- [x] VERIFIED on Retail and Forever (answer 675b): the number of a set is the column `What` of `GlobalPlayerConditionSet`, not `ID`; the `ID` of that row finds its conditions. In the Retail 12.1.5.70783 table `What` 29 tests the Trading Post introductions and 35 (Assisted Combat) has the text "Requires level 10"; `ID` 29 and 35 test other quests.
- [x] The Trading Post: VERIFIED expression 38537 asks for a world state other than 0 on Retail and PTR, and does not exist on Forever. So it is available on Retail and PTR (INFERRED: the server sets the state), and not on Forever.
- [x] The tutorials tab is available to each character: no client has a condition in set 37 (VERIFIED rows). Inputs of both: `A_Admin.SetTradingPostAvailable(boolean)` and `A_Admin.SetTutorialsTabAvailable(boolean)`.
- [x] The Traveler's Log of Retail and PTR needs the completed quest 66858 or 66959, or aura 424143 (VERIFIED rows: PlayerCondition 106228). Before, its tab is disabled, and its tooltip sends the player to the Trading Post. Forever has no set 29: available to each character.
- [x] `A_Admin.SetTravelersLogAvailable(boolean)` replaces the answer of the condition.
- [x] Without a player neither is available. VERIFIED, as above.

## Implementation inventory

- `crates/sim-system/src/c_api/c_player_info_travelers_log.rs` — the queries and the inputs.
- `crates/sim-base/src/c_api/forever_startup.rs` — the defaults.

## Tests asserting this spec

- `tests/perks_program_supplied_consumers.rs` — the tabs of the stock journal.
