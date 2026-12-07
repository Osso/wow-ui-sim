# Scenario presentation

The current scenario can supply its proving-ground wave, bonus-step replacement pairs, and completion classification. Native defaults are UNKNOWN; the projections below are INFERRED from selected original consumers.

## What it must do

- [x] Retail `C_Scenario.GetProvingGroundsInfo` supplies medal, current wave, maximum wave and duration to the proving-ground tracker. No active wave supplies zero duration. `StartWorldElapsedTimer` accepts a proving-ground timer when a wave exists (WorldElapsedTimerConstantsDocumentation.lua:15; ScenarioObjectiveTracker.lua:699–719).
- [x] Retail `C_Scenario.GetSupersededObjectives` supplies an ordered list of replacement/superseded step pairs to the original bonus tracker (Blizzard_BonusObjectiveTracker.lua:25–41).
- [x] Retail `C_Scenario.TreatScenarioAsDungeon` directs the completion alert to the dungeon or scenario subsystem (AlertFrames.lua:558–578).

- [ ] INFERRED projection on Retail and Forever: the host supplies projected point icons and independent area vertices per compatible map. The original World Map must position the icons and draw only the selected map's polygons. Valid maps with no accepted point records return one empty table; missing-map Lua result arity is UNKNOWN. VERIFIED (R88h195, Retail 70688): one point selects the icon path; more than two points select the area path. The Lua declaration is `ScenarioInfoDocumentation.lua:69,293` in both profiles. The selected map provider calls the icon query at `ScenarioDataProvider.lua:23` and `DrawAll` at `:88`.

## Implementation inventory

- `src/lua_api/state_types/mythic_plus_scenario.rs`: received scenario presentation.
- `src/c_api/c_scenario_bonus.rs`: query projections.
- `src/c_api/c_scenario_info.rs`, `src/lua_api/frame/methods/misc/group_timer.rs`: point record and area draw projections.
- `src/c_api/challenge_run/timers.rs`: timer context validation.

## Tests asserting this spec

- `tests/challenge_mode_run.rs`, `tests/player_actions_consumers.rs`: original trackers and alerts.

- `tests/blizzard_shared_map_data_providers_loads.rs`, `tests/globals_legacy_quest_blobs.rs`: original map icon and area providers.

## Out of scope

Native scenario server progression, automatic wave generation, criteria eligibility and world-to-map projection.
