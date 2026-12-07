# Scenario presentation

The current scenario can supply its proving-ground wave, bonus-step replacement pairs, completion classification, and map-specific icons. Native defaults are UNKNOWN; the projections below are INFERRED from selected original consumers.

## What it must do

- [x] Retail `C_Scenario.GetProvingGroundsInfo` supplies medal, current wave, maximum wave and duration to the proving-ground tracker. No active wave supplies zero duration. `StartWorldElapsedTimer` accepts a proving-ground timer when a wave exists (WorldElapsedTimerConstantsDocumentation.lua:15; ScenarioObjectiveTracker.lua:699–719).
- [x] Retail `C_Scenario.GetSupersededObjectives` supplies an ordered list of replacement/superseded step pairs to the original bonus tracker (Blizzard_BonusObjectiveTracker.lua:25–41).
- [x] Retail `C_Scenario.TreatScenarioAsDungeon` directs the completion alert to the dungeon or scenario subsystem (AlertFrames.lua:558–578).
- [ ] Retail and Forever `C_ScenarioInfo.GetScenarioIconInfo(mapID)` returns supplied icon rows with x, y, atlas and description, or no result for absent maps (ScenarioInfoDocumentation.lua:69,293; ScenarioDataProvider.lua:18–33,101–104).

## Implementation inventory

- `src/lua_api/state_types/mythic_plus_scenario.rs`: received scenario presentation.
- `src/c_api/c_scenario_bonus.rs`, `src/c_api/c_scenario_info.rs`: query projections.
- `src/c_api/challenge_run/timers.rs`: timer context validation.

## Tests asserting this spec

- `tests/challenge_mode_run.rs`, `tests/player_actions_consumers.rs`, `tests/blizzard_shared_map_data_providers_loads.rs`: original trackers, alerts and map pins.

## Out of scope

Native scenario server progression, automatic wave generation, and scenario blob rendering (`ScenarioPOIFrame.DrawAll`). Map pins are a separate observable: the selected provider acquires them before refreshing the blob.
