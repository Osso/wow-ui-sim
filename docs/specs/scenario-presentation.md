# Scenario presentation

`C_Scenario` has nine functions and one contract on Retail, PTR, Forever and Mists. Wrath, Era and Anniversary have no scenario model: only shared Classic files name the functions there, and a temporary default answers them.

**VERIFIED** unless marked: clean room answers 347, part 1, 349 and 350 (Retail 12.1.5.70688, PTR 12.1.7.70668, Forever 1.60.1.70707, Mists 5.5.4.70631). It replaces the older profile-specific results, among them `nil` rewards on Retail and the `evergreen-scenario` texture kit on PTR.

## What it must do

- [ ] `GetInfo()` has 13 results: name, stage, number of stages, flags, `false`, `false`, completed, experience, money, type, area name, texture kit or nil, scenario ID. The stage is the order of the current step plus 1, 0 without a current step. The number of stages is 0 when the scenario is complete; the stage stays that of the stored step. The area name is `UNKNOWN` without an area record. Outside: `nil, 0, 0, 0, false, false, false, 0, 0, 0, nil, nil, 0`.
- [ ] INFERRED: the stages are the steps but the bonus steps, in the order of their IDs. The scenario is complete when all of them are.
- [ ] `GetStepInfo([stepID])` has 12 results: title, description, number of criteria, failed, bonus step, for the current step only, shows the bonus objective, number of spells, spells, weighted progress, reward quest ID (0 if none), widget set ID. A step ID follows the number rule of Lua: `"5"` and `"0x5"` are numbers and a fraction is cut. An argument that is not a number (nil, a boolean, a table, `""`, `"abc"`) is ignored. A step ID is read also outside a scenario. No step or an unknown step: `nil, nil, 0, false, false, false, false, 0, nil, nil, nil, nil`.
- [ ] A step has failed when one of its criteria has the failed flag. `C_ScenarioInfo.GetScenarioStepInfo().stepFailed` has the same value.
- [ ] Results 5 to 7 are false for a step that is not a bonus step. Result 6 is true while the related step of the bonus step is the current step. Result 7 is the server entry of the bonus step (`shown_bonus_steps`); without an entry it is true here and false in `GetScenarioStepInfo`.
- [ ] The spells are always those of the current step, as an array of `{ spellID, spellName, spellIcon }`; empty if there are none. The name is `""` without a name record, the icon nil without an icon. `A_Admin.SetScenarioCriteria` takes them as the optional array `spells` of spell IDs in its step row and then fires `SCENARIO_SPELL_UPDATE` last (INFERRED order). `CastSpellByID` [accepts them](spell-usability.md). Test: `tests/scenario_model.rs::cast_spell_by_id_accepts_the_spells_of_the_current_step`.
- [ ] `C_ScenarioInfo.GetScenarioInfo()` has the values of `GetInfo`, and no values outside a scenario. It ignores an argument.
- [ ] `C_ScenarioInfo.GetScenarioStepInfo([stepID])` has the values of `GetStepInfo`, but result 7 as above, and `spells` rows of `{ spellID, name, icon }`. nil is the current step. An unknown step gives no values. A value that is no int32 number is an error (`docs/specs/number-argument-errors.md`).
- [ ] `TreatScenarioAsDungeon()` is true only in a scenario of type 3, the type of `GetInfo`.
- [ ] `GetProvingGroundsInfo()` has four numbers: medal index, current wave, last wave, duration; all 0 without a supplied wave. A proving-ground timer starts only with a supplied wave.
- [ ] `GetBonusSteps([table])` and `GetSupersededObjectives([table])` clear and return the table of the caller, or return a new one; it is empty outside a scenario. A bonus step is in the list only if its related step is 0 or the current step. A pair `{stepID, supersededStepID}` is in the list only while the replaced step is an active bonus step; the related-step rule applies to the replacing step.
- [ ] `GetBonusStepRewardQuestID(stepID)` is always a number, 0 for an unknown step or no reward. The current scenario has no effect. The same number rule applies; an argument that is not a number is a usage error.
- [ ] `ShouldShowCriteria()` is the stored flag of [the challenge run](challenge-mode-run.md#scenario-state-messages), true at the start.
- [ ] Known gaps: the state has no weighted progress, no widget set and no server list of hidden bonus steps (results 10, 12 and 7 of `GetStepInfo`). `IsInScenario()` follows the supplied state, not the scenario ID, because the ID is optional in `A_Admin.SetScenarioCriteria`.

Stock readers: `Blizzard_ScenarioObjectiveTracker.lua` and `Blizzard_BonusObjectiveTracker.lua` (Retail, PTR, Forever); `Wrath/WatchFrame.lua:1709-1957`, `Mists/WorldStateFrame.lua:216-229` (Mists); `AlertFrames.lua` and `ScenarioDataProvider.lua` (all). No stock Mists file registers `LFG_COMPLETION_REWARD`.

The tracker reads `spellName` and `spellIcon` from a spell row of `GetStepInfo` (`Blizzard_ScenarioObjectiveTracker.lua:446,1134`).

### World Map projection

- [ ] INFERRED projection on Retail and Forever: the host supplies projected point icons and independent area vertices per compatible map. The original World Map must position the icons and draw only the selected map's polygons. Valid maps with no accepted point records return one empty table; missing-map Lua result arity is UNKNOWN. VERIFIED (R88h195, Retail 70688): one point selects the icon path; more than two points select the area path. The Lua declaration is `ScenarioInfoDocumentation.lua:69,293` in both profiles. The selected map provider calls the icon query at `ScenarioDataProvider.lua:23` and `DrawAll` at `:88`.

## Implementation inventory

- `crates/sim-base/src/lua_api/state_types/mythic_plus_scenario.rs`: received scenario presentation.
- `crates/sim-quests/src/c_api/c_scenario_info/scenario.rs`: the `C_Scenario` queries. `information.rs`: the shared step and spell records and the two `C_ScenarioInfo` queries. `proving_grounds.rs`: `GetProvingGroundsInfo`.
- `crates/sim-quests/src/c_api/c_scenario_info/map_icons.rs`, `src/lua_api/frame/methods/misc/group_timer.rs`: point record and area draw projections.
- `src/c_api/challenge_run/scenario.rs`: criteria, failed steps, criteria flag and events. `timers.rs`: timer context validation.

## Tests asserting this spec

- `tests/scenario_model.rs`: the results and events on all four clients.
- `tests/challenge_mode_run.rs`, `tests/player_actions_consumers.rs`: original trackers and Retail alerts.
- `tests/forever_scenario_bonus.rs`: reuse the original Forever bonus block across a pending reward, no reward and the pending reward again. Only the pending reward shows `RETRIEVING_DATA`. Leaving hides the tooltip and clears the block flag. This checks the waiting state, not delivery.

- `tests/mists_scenario_state.rs`: the stock Mists watch frame, completion alert, proving-ground timer and World Map.
- `tests/blizzard_shared_map_data_providers_loads.rs`, `tests/globals_legacy_quest_blobs/blob_frames.rs`: original map icon and area providers.

## Out of scope

Native scenario server progression, automatic wave generation, criteria eligibility and reward data or delivery. World-to-map projection is out of scope.
