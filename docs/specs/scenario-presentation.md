# Scenario presentation

This spec covers the active step's reward quest ID and five `C_Scenario` bonus and presentation readers. The Forever 1.60.1.70707 extension reuses the five Retail readers except for the no-reward result. PTR is out of scope for that extension.

**VERIFIED (native registration):** `pr46-49-decomp-answers.md:341–353` records all five names in the startup registrations for Forever 1.60.1.70707 and Retail 12.1.5.70688. This evidence does not establish their native return values or defaults.

## What it must do

- [x] Retail `C_Scenario.GetProvingGroundsInfo` supplies medal, current wave, maximum wave and duration to the proving-ground tracker. No active wave supplies zero duration. `StartWorldElapsedTimer` accepts a proving-ground timer when a wave exists (WorldElapsedTimerConstantsDocumentation.lua:15; ScenarioObjectiveTracker.lua:699–719).
- [x] Retail `C_Scenario.GetSupersededObjectives` supplies an ordered list of replacement/superseded step pairs to the original bonus tracker (Blizzard_BonusObjectiveTracker.lua:25–41).
- [x] Retail `C_Scenario.TreatScenarioAsDungeon` directs the completion alert to the dungeon or scenario subsystem (AlertFrames.lua:558–578).

### Active step reward quest ID

- [ ] **INFERRED (simulator contract, not native verification):** On Retail, Forever, and PTR, result 11 of `C_Scenario.GetStepInfo()` for the active step is the supplied numeric reward quest ID, or `0` if no reward quest ID was supplied. The inactive tuple is unchanged.
- **VERIFIED (selected original Lua):** `Blizzard_ObjectiveTracker.toc` selects `Blizzard_ScenarioObjectiveTracker.lua` at line 31 on Retail and Forever and line 33 on PTR. The original `OnGet` reads result 11 at `Blizzard_ScenarioObjectiveTracker.lua:1027` on Retail and Forever and `:1040` on PTR. When the value is not `0`, it uses the ID to look up the first item reward's icon.

### Forever 1.60.1.70707 reader contract

**VERIFIED (selected source):** Forever uses game type `camelot` and family `mainline`. `Blizzard_ObjectiveTracker.toc:31,40` selects `Blizzard_ScenarioObjectiveTracker.lua` and `Blizzard_BonusObjectiveTracker.lua`. `Blizzard_FrameXML.toc:49` selects `Mainline/AlertFrames.lua` through `[Family]`.

- [ ] **INFERRED:** `GetBonusSteps()` returns an ordered list of the supplied active scenario's bonus-step IDs, or an empty table if there are none. `BonusObjectiveTrackerMixin:OnEvent` reads the list for `CRITERIA_COMPLETE` and `ProcessScenarioBonusObjectives` reads it to process the bonus blocks (`Blizzard_BonusObjectiveTracker.lua:95–111,236–245`).
- [ ] **INFERRED:** `GetBonusStepRewardQuestID(stepID)` returns the supplied quest ID for a matching active bonus step and `0` if there is no reward. `BonusObjectiveBlockMixin:TryShowRewardsTooltip` returns early on `0`, with the comment `-- huh, no reward` (`Blizzard_BonusObjectiveTracker.lua:635–639`). The criteria-completion handler also checks for `0` before calling the reward toast (`:109–111`). Retail keeps its existing `nil` result when there is no reward.
- [ ] **INFERRED:** `GetSupersededObjectives()` returns the supplied ordered pairs `{replacementStepID, supersededStepID}`, or an empty table if there are none. `GetScenarioSupersedingStep` uses the second value to find the first when the tracker frees or processes a bonus block (`Blizzard_BonusObjectiveTracker.lua:25–41,236–245`).
- [ ] **INFERRED:** `GetProvingGroundsInfo()` returns the supplied medal index, current wave, maximum wave, and duration in seconds, or four zeroes if there is no supplied wave. `ScenarioTimerMixin:CheckTimers` uses these values to activate the proving-ground block only if duration is positive (`Blizzard_ScenarioObjectiveTracker.lua:699–720`).
- [ ] **INFERRED:** `TreatScenarioAsDungeon()` returns the supplied classification boolean, with `false` as the simulator default. The `LFG_COMPLETION_REWARD` handler checks it for an active scenario when it selects the scenario or dungeon alert branch (`Blizzard_FrameXML/Mainline/AlertFrames.lua:565–585`). This specifies the branch input only, not the alert outcome.

### Mists 5.5.4

Mists has the nine `C_Scenario` functions and `C_ScenarioInfo.GetScenarioIconInfo`. The rules are VERIFIED for 5.5.4.70631 (clean room answer 345, part 3) unless marked. They differ from our Retail results.

- [ ] `GetInfo` has 13 results: name, stage, number of stages, flags, `false`, `false`, completed, experience, money, type, area name, texture kit or nil, scenario ID. The number of stages is 0 when the scenario is complete. INFERRED: it is complete when all its steps but the bonus steps are. Outside: `nil, 0, 0, 0, false, false, false, 0, 0, 0, nil, nil, 0`.
- [ ] `GetStepInfo([stepID])` has 12 results: title, description, number of criteria, failed, bonus step, for the current step only, shows the bonus objective (INFERRED: each bonus step), number of spells, table of spells, weighted progress, reward quest ID, widget set ID. A step ID is read also outside a scenario. No step or an unknown step: `nil, nil, 0, false, false, false, false, 0, nil, nil, nil, nil`.
- [ ] `TreatScenarioAsDungeon` is true in a scenario of type 3, the type of `GetInfo`.
- [ ] `GetProvingGroundsInfo` has four numbers, all 0 without a supplied wave. The stock timer needs a duration above zero (`Mists/WorldStateFrame.lua:216-229`). A proving-ground timer starts only with a supplied wave.
- [ ] `GetBonusSteps([table])` and `GetSupersededObjectives([table])` clear and return the table of the caller, or return a new one; it is empty outside a scenario. A pair `{stepID, supersededStepID}` is in the list only while the replaced step is an active bonus step.
- [ ] `GetBonusStepRewardQuestID(stepID)` is always a number, 0 for an unknown step. The current scenario has no effect. An argument that is not a number is a usage error.
- [ ] `ShouldShowCriteria` is the stored flag of [the challenge run](challenge-mode-run.md), true at the start.
- [ ] The stock stage block (`Wrath/WatchFrame.lua:1709-1957`), completion alert (`Classic/AlertFrames.lua:450-462`) and World Map (`ScenarioDataProvider.lua:22-23,87-88`) read these results. No stock Mists file registers `LFG_COMPLETION_REWARD`.
- [ ] Known gaps: the scenario state has no area name, failed step, spells, weighted progress, widget set or related step.

### World Map projection

- [ ] INFERRED projection on Retail and Forever: the host supplies projected point icons and independent area vertices per compatible map. The original World Map must position the icons and draw only the selected map's polygons. Valid maps with no accepted point records return one empty table; missing-map Lua result arity is UNKNOWN. VERIFIED (R88h195, Retail 70688): one point selects the icon path; more than two points select the area path. The Lua declaration is `ScenarioInfoDocumentation.lua:69,293` in both profiles. The selected map provider calls the icon query at `ScenarioDataProvider.lua:23` and `DrawAll` at `:88`.

## Implementation inventory

- `src/lua_api/state_types/mythic_plus_scenario.rs`: received scenario presentation.
- `src/c_api/c_scenario_bonus.rs`: query projections.
- `src/c_api/c_scenario_info/tracker.rs`: `GetInfo`, `GetStepInfo`, `IsInScenario`.
- `src/c_api/c_scenario_info/mists.rs`: the Mists results. `proving_grounds.rs`: `GetProvingGroundsInfo` of all these clients.
- `src/c_api/c_scenario_info/map_icons.rs`, `src/lua_api/frame/methods/misc/group_timer.rs`: point record and area draw projections.
- `src/c_api/challenge_run/timers.rs`: timer context validation.

## Tests asserting this spec

- `tests/challenge_mode_run.rs`, `tests/player_actions_consumers.rs`: original trackers and Retail alerts. Add active-step result 11 and original reward-icon coverage in `tests/challenge_mode_run.rs`.
- `tests/forever_scenario_bonus.rs`: reuse the original Forever bonus block across a pending reward, no reward and the pending reward again. Only the pending reward shows `RETRIEVING_DATA`. Leaving hides the tooltip and clears the block flag. This checks the waiting state, not delivery.

- `tests/mists_scenario_state.rs`: the stock Mists watch frame, completion alert, proving-ground timer and World Map.
- `tests/blizzard_shared_map_data_providers_loads.rs`, `tests/globals_legacy_quest_blobs/blob_frames.rs`: original map icon and area providers.

## Out of scope

The Forever extension covers only these five readers and their supplied inputs. It does not add PTR registrations, native scenario server progression, automatic wave generation, criteria eligibility, reward data or delivery, or end-to-end reward tooltip, toast, or completion alert support. World-to-map projection is out of scope.
