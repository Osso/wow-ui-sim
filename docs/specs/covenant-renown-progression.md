# Covenant Renown progression

Retail and Forever expose active covenant progress, supplied level rows and weekly/catch-up state. INFERRED contract based on `CovenantSanctumDocumentation.lua:65–171` and selected UI consumers.

## What it must do

- [ ] `GetRenownLevel` reports the active covenant level; no supplied covenant reports level zero.
- [ ] `GetRenownLevels(covenantID)` returns the supplied dense level records of that covenant. Without them it returns the levels of the client table RenownRewards, one row for each level with a reward, `locked` above the current level; `isMilestone` is bit 0 and `isCapstone` bit 1 of the flags of all its rows. The current level is the supplied active level, 1 without data, for every covenant (VERIFIED on Retail, PTR and Forever, clean-room 413 and 416). Unknown covenant IDs have no rows. INFERRED from the table: a level with only conditional rows is always there, because those rows are the variants for the sexes, factions or quest states.
- [ ] `HasMaximumRenown` derives from the final supplied level; weekly capped and catch-up status are separate supplied values.
- [ ] `RequestCatchUpState()` synchronously emits `COVENANT_RENOWN_CATCH_UP_STATE_UPDATE` for the local supplied snapshot.
- [ ] A change in supplied active level emits the documented new/old level event and the active covenant getter identifies the same covenant.

- [ ] `C_Covenants.GetCovenantIDs()` returns one array, 1 to n, with the ID of every row of the client table Covenant. No flag, condition or player data filters it. VERIFIED on Retail, PTR and Forever (clean-room 416); ascending order is INFERRED.
- [ ] `C_Covenants.GetCovenantData(id)` returns a table for each ID of `GetCovenantIDs` and one nil for another ID (VERIFIED on Retail, PTR and Forever, clean-room 416). A covenant without a `UiCovenantDisplayInfo` row has an empty `textureKit` and sounds 0 (INFERRED).
- [ ] Mists has no `GetCovenantIDs`, `GetCovenantData` or `GetRenownLevels` (VERIFIED, clean-room 416). `C_Covenants` is absent on Mists, Era, Anniversary and Wrath (INFERRED for the last three: their stock files do not name it).

## How it works

- [Covenant Renown model](../wiki/systems/covenant-renown-rewards.md)
- [Host input](../admin-api/scenario-observations.md)

## Implementation inventory

- `src/c_api/scenario_observations/covenant_renown.rs` — level records and state transitions.
- `crates/sim-quests/src/c_api/covenant_display.rs` — covenant IDs and data from `data/blizzard/db2/<build>/covenant-display.json`, made by `tools/gen_covenant_display.py`.

## Tests asserting this spec

- `tests/api_gaps_33_covenant.rs::renown_button_and_rewards_follow_covenant_progression` — original `LandingPageRenownButtonMixin.UpdateRenownLevel` (`Blizzard_LandingRenownButton.lua:30–32`).
- `tests/api_gaps_33_covenant.rs::renown_levels_come_from_the_client_table` — table levels and `locked`.
- `tests/c_system_api.rs::test_c_covenants_get_covenant_ids` — the IDs of each client table.
- `tests/c_system_api.rs::test_c_covenants_get_covenant_data_for_each_id` — a table for each ID, nil for the next one.

## Known gaps (current cycle)

- [ ] Native server progression and catch-up policy are not imported.

## Out of scope

- Server requests, covenant switching quests, and the independent major-faction Renown system.
