# Trading Post, Traveler's Log and tutorials tab

`C_PlayerInfo.IsTradingPostAvailable`, `IsTravelersLogAvailable` and `IsTutorialsTabAvailable` decide the tabs of the stock Encounter Journal (`GameRulesUtil.lua:107,131`, `Blizzard_EncounterJournal.lua:862,888`).

## What it must do

- [x] The functions exist on Retail, PTR and Forever only, as in the native name lists of the clients. VERIFIED (answer 656, Q6) for the decisions: a world state expression for the Trading Post, and a condition of the player for the other two. No level is compared.
- [x] Retail and PTR: the Trading Post and the tutorials tab are available to a character (INFERRED); inputs `A_Admin.SetTradingPostAvailable(boolean)` and `A_Admin.SetTutorialsTabAvailable(boolean)`.
- [x] Forever: both are not available. UNKNOWN natively.
- [x] The Traveler's Log is not available before `A_Admin.SetTravelersLogAvailable(true)`: its tab is disabled, and its tooltip sends the player to the Trading Post.
- [x] Without a player the tutorials tab is not available. VERIFIED, as above.

## Implementation inventory

- `crates/sim-system/src/c_api/c_player_info_travelers_log.rs` — the queries and the inputs.
- `src/c_api/forever_startup.rs` — the defaults.

## Tests asserting this spec

- `tests/perks_program_supplied_consumers.rs` — the tabs of the stock journal.
