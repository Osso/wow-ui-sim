# Supplied challenge run and scenario criteria

## Contract

The environment owns at most one active challenge run. Admin input supplies its challenge-map ID, event map ID, key level, affix IDs, charged flag, deaths and time lost. The event map ID is explicit input; its identity is not inferred from the challenge-map ID or UI-map ID. No catalogue or difficulty policy is inferred. Starting stores the snapshot before `CHALLENGE_MODE_START(eventMapID)`. Clearing removes the active run and its timers before `WORLD_STATE_TIMER_STOP(timerID)` and `CHALLENGE_MODE_RESET(eventMapID)`. Completion first stores the supplied completion snapshot, removes the run/timers, then emits `CHALLENGE_MODE_COMPLETED`.

Map metadata is an environment-local supplied catalogue. Existing metadata is not expanded with invented entries. A missing supplied map has no result on the modeled profiles. Ordered criteria belong to a supplied scenario step. Updates replace that step's ordered rows before one `SCENARIO_CRITERIA_UPDATE(criteriaID)` per changed supplied row. Returned records and affix arrays are detached copies. The modern namespace is used; retired `C_Scenario.GetCriteriaInfo*` members remain retired.

World elapsed timer records belong to the active run and contain the supplied timer ID, display name, type and elapsed seconds. They are exposed before `WORLD_STATE_TIMER_START(timerID)`. Set/advance are explicit, nonnegative finite inputs; no wall clock is used. Missing timers have no result. Run reset/completion removes its timers.

## Pinned declarations and publication

Paths below are relative to each profile's pinned `AddOns/Blizzard_APIDocumentationGenerated/` cache; the committed manifests select the inputs.

| Profiles | File and lines | Members |
|---|---|---|
| Retail, PTR, Forever | `ChallengeModeInfoDocumentation.lua:34,43,81,154,163,273` | `GetActiveChallengeMapID`, `GetActiveKeystoneInfo`, `GetDeathCount`, `GetMapTable`, `GetMapUIInfo`, `IsChallengeModeActive` |
| Mists, Era, Anniversary | `ChallengeModeInfoDocumentation.lua:11,129,138,202` | `GetActiveChallengeMapID`, `GetMapTable`, `GetMapUIInfo`, `IsChallengeModeActive`; no key-info or death-count additions |
| Retail, PTR, Forever | `ScenarioInfoDocumentation.lua:11-41,263-284` | modern criteria readers and 14-field record |
| Mists, Era, Anniversary | `ScenarioInfoDocumentation.lua:11-39,256-277` | same modern criteria readers and record |
| Wrath | No corresponding pinned files | No new namespace members |

The already-present elapsed-timer globals keep their publication scope. Wrath is excluded from routing and retains its pre-existing ungrounded `(id, 0, 0)` placeholder; native Wrath elapsed-timer behavior requires a separate lane. `WorldStateInfoDocumentation.lua:64-83` declares start/stop payloads; `WorldElapsedTimerConstantsDocumentation.lua:14` declares ChallengeMode=1 on modern profiles. Admin input supplies timer types; it does not infer them.

## Display-season map table

**VERIFIED (Retail 12.1.5.70688, R88ew):** `C_ChallengeMode.GetMapTable()` builds a dense integer table from local DB2 rows on the callback success path. **INFERRED (R88ew):** the values are `MapChallengeModeID`s from `MythicPlusSeasonTrackedMap`, filtered by the current `DisplaySeasonID`, available before map-info events. **UNKNOWN (R88ew):** a possible player check outside the collector, and the empty-source paths; the simulator applies no player check. The tracked rows come from the pinned Retail 12.1.5.70391 CSV through `tools/gen_mythic_plus_season_maps.py` and `crates/sim-data/data/mythic_plus_season_maps.rs`.

**INFERRED (R88ew):** Retail and Forever default to the highest `DisplaySeasonID` in the Retail data (37). `A_Admin.SetCurrentDisplaySeasonID(id)` supplies another display season for tests on those profiles. The 1.60.1.70707 tracked-map export was unavailable, so Forever uses the Retail rows as an inferred data source; its declaration of `GetMapTable` is present.

**VERIFIED (current simulator code):** Tracked-season map rows, the Retail ChallengesFrame title query, the admin setter, and the season-37 default apply only to Retail and Forever. PTR keeps its existing `C_SeasonInfo.GetCurrentDisplaySeasonID` registration and legacy map-table path with display-season state `0`; Wrath keeps its seeded one-element `{2}` map table. Retail and Forever title consumers read the optional numeric `C_MythicPlus.GetCurrentUIDisplaySeason()` result (pinned `MythicPlusInfoDocumentation.lua:41-47`) and `GetExpansionLevel()` (`Blizzard_ChallengesUI/Mainline/Blizzard_ChallengesUI.lua:280-290`). **INFERRED:** the title number is expansion-local, not the tracked-map DB2 row ID: Retail defaults to Midnight Season 1; Forever has no supplied default title season. `A_Admin.SetMythicPlusTitleSeason(expansion, seasonNumberOrNil)` supplies both title inputs independently of the tracked-map ID.

## Map metadata validation

`SetChallengeModeMapInfo` accepts a supplied table. `name`, `id`, `timeLimit`, `backgroundTexture`, and `mapID` are required. Only `texture` can be omitted or nil; the getter returns nil in its fourth result without substituting an asset. The fifth result is the supplied numeric `backgroundTexture`. Retail 70448, PTR 70493 and Forever declare these two numeric results at `ChallengeModeInfoDocumentation.lua:178-179`; Mists, Era and Anniversary declare the same nilability at lines 152-153.

Invalid metadata errors identify `mapInfo.<field>`, including missing required fields, wrong types, integer conversion failures and invalid time limits. They do not expose the temporary bridge stack index `argument -1`. A rejected call does not replace previously supplied metadata. The original ChallengesUI dungeon-icon consumer must observe both supplied texture values and nil after texture omission. No native dungeon-to-texture relationship is inferred.

## Mists medals

Clean-room answers 283 and 284 (Mists 5.5.4.70631), VERIFIED unless the line says INFERRED. The other clients keep the inferred three flat limits.

- `GetNumMedals(mapID)` and `GetChallengeModeMapTimes(mapID)` take an instance map ID. They find the challenge whose `mapID` is equal and never use the argument as a challenge ID.
- The number of medals is field 4 of the `MapChallengeMode` record. The times are that many entries (at most five) of `CriteriaCount`, in seconds and in record order, zeros included. A map without a record gives 0 and an empty table.
- A nil argument gives the usage error. A value that is not a signed 32-bit number gives the range error with the usage. A numeric string is accepted and a fraction is cut.
- `GetChallengeBestTime(mapID)` gives no values without a record.
- `C_MythicPlus.GetSeasonTimesForMap(challengeID)` gives the fastest and the latest time in milliseconds, and the medal of the fastest run. The medal is supplied run data. INFERRED for a run without one: the highest of the five limits that is not less than the whole seconds of the run.

## Selected consumers

Retail selects `Blizzard_ObjectiveTracker.toc` and `Blizzard_ChallengesUI_Mainline.toc`. PTR selects unified `Blizzard_ObjectiveTracker.toc` and `Blizzard_ChallengesUI.toc` (Standard family). Forever selects the objective tracker but its `camelot` game type excludes the ChallengesUI TOC (`standard, mists` only). Scenario criteria and timer proof use the unmodified selected `Blizzard_ScenarioObjectiveTracker.lua`, original XML frames and method identity. Mists has a Mists ChallengesUI and legacy WorldStateFrame timer consumer; Era/Anniversary exclude that mists-only TOC. Wrath is excluded.

## Keystone globals

`GetActiveKeystoneInfo` publishes three non-nil outputs (declaration `ChallengeModeInfoDocumentation.lua:43-52`: number, table of numbers, bool) and never returns nothing. The client getter has no "is a run active" test and derives no output from another: it reports the key level, the four-slot affix array and the charged byte verbatim (decomp answer 12.1.5, Round 1). The affix list fills at most four slots and stops at the first zero slot; the charged byte is separate and is not derived from keystone spending.

The simulator stores those three globals apart from the active run, because the client has exactly three writers for them and none of them is run bookkeeping (decomp answer, Round 3, builds Retail 12.1.5.70688 and Forever 1.60.1.70707, whole-code writer sweep done twice by independent implementations, both agreeing):

1. one applicator that copies new run values — level, four affixes and charged byte — from a decoded server message;
2. two complementary reset routines that store zero to all three.

No fourth writer exists, and the charged byte has exactly one reader, this getter. **Proved.**

`A_Admin.StartChallengeRun` is the applicator: it stores the supplied level, at most four affix IDs and `wasActiveKeystoneCharged` in the keystone store as well as the run record. `A_Admin.ResetActiveKeystoneInfo(preserveKeystoneFields)` models the reset pair together with its skip bit: a falsy argument stores level `0`, four zero affix slots and `false`; a truthy argument leaves all three unchanged. The routine-selection bit is not modelled, because both routines write the same zeros to the same three globals and nothing observable distinguishes them.

`ClearChallengeRun` and `CompleteChallengeRun` remove only run bookkeeping. They do not zero the keystone globals: no writer is attributed to a named event, so the getter keeps reporting the applied values after a run ends until a reset input runs. A fresh environment returns level `0`, an empty affix list and `false`.

Pinned Retail, PTR and Forever consumers read the getter outside a run and agree with that split. `Blizzard_PTRFeedback/Blizzard_Reports.lua:339-341` builds the encounter-report string from the current values and treats `keystoneLevel > 0` as a keystone run, so a report taken after a run ends still carries that run's level until a reset. `Blizzard_UnitPopupShared/UnitPopupSharedButtonMixins.lua:1190-1195` reads the charged byte to enable the challenge-mode reset button (`not energized`). `Blizzard_ObjectiveTracker/Blizzard_ScenarioObjectiveTracker.lua:795` reads level, affixes and charged when the tracker activates the challenge-mode block, and `GetDeathCount` returns nothing when no run is active.

Proved: the three writer classes and the absence of a fourth (both builds); the charged byte's single reader; the four-slot array with its first-zero stop; both resets are doubly gated on one shared flags word, one bit selecting the routine and a second bit making both skip level, affixes and charged so the values persist.

Not proved: PTR 12.1.7 was not analysed and Retail 12.1.5.70575 is not held, so both keep this contract on evidence from 70688 and 70707 rather than their own bytes. The specific event that reaches either reset routine cannot be separated (challenge completed, leaving the instance, an explicit reset and next-run start are indistinguishable in both images), and the identity of the server message that reaches the applicator is also unproved; the applicator is proved message-driven only as a class, through a handler slot whose sole call site is inside the client's server-message dispatcher. The meanings of the two flags bits are unproved. The companion integer and the neighbouring cluster entries that the skip bit also covers are not modelled.

## InTimeBL boundary

Core reads map ID and active flag on addon load/start/resync, key level and deaths on start, `(name, elapsed)` from world timer 1, and map time limit from result 3. Tracker reads the current scenario step count and each indexed criteria record; it distinguishes weighted forces from boss criteria (165, or 0 with total=1), uses `quantityString`, `totalQuantity`, `assetID`, completion and description. Recorder reads the last completion snapshot. Forecast refresh uses a one-second `C_Timer.NewTicker` and `GetTime()-startTime`, so a controllable common clock is required for deterministic minutes-long acceptance.

## Criteria rendering boundary

Original modern ScenarioObjectiveTracker initialization calls `C_Scenario.ShouldShowCriteria` unguarded at line 74 on Retail, PTR and Forever. The member is a real native function in 1.60.1 Forever and 12.1.5 Retail; the generated documentation omits the whole `C_Scenario` namespace, so its silence is not evidence of absence. The producer is modeled on Retail, PTR and Forever, and original criteria rendering has a producer. Do not swallow an initialization error or replace vendor behavior.

## Proof requirements

Each original-consumer selector must contradict constant/no-op producers independently. Preserve byte-identical tests on a producer-subtracted RED sibling. Add external InTimeBL forecast acceptance without changing its sources. Final gates include all seven zero-warning checks, default-mode Retail/PTR stock with bound binary/revision/argv/receipt, individual added-key tracing, formatting and changed-code readability.

## Scenario criteria visibility

Native evidence for `C_Scenario.ShouldShowCriteria` comes from decompilation `623b7b8c` of Forever 1.60.1.70707 and Retail 12.1.5.70688 (VERIFIED):

- `C_Scenario` is created at start-up with exactly nine members, the same nine in the same order in both builds: `GetInfo`, `GetStepInfo`, `IsInScenario`, `TreatScenarioAsDungeon`, `GetProvingGroundsInfo`, `GetBonusSteps`, `GetBonusStepRewardQuestID`, `GetSupersededObjectives`, `ShouldShowCriteria`. Nothing about them is version-scoped between the two builds.
- `ShouldShowCriteria` loads one process-wide cached flag and pushes exactly one real boolean. It has one path, so it cannot return nothing or `nil`. It never reads the scenario, the step or the criteria table.
- The flag lives in statically initialized data, its initializer is true in both builds, and no start-up code writes it. Nothing resets it when a scenario ends, so a call before any payload returns true with or without a running scenario.
- Two writers maintain it. One mirrors a boolean carried by an internal client payload and notifies the observer the client pairs with `SCENARIO_CRITERIA_SHOW_STATE_UPDATE(bool)`. One forces the flag to true under a local condition. The payload identity, the origin of its boolean, whether it ever carries false in normal play, and the local condition are all UNKNOWN.
- Pinned Forever FrameXML consumes the event but passes the global `show` instead of its local `shouldShow`, so its own setter receives `nil` after the event. That is a consumer quirk, not a native contract.

Simulator contract: one flag per environment, default true, held independently of scenario data. Supplying or replacing scenario criteria does not change it, and the getter always returns one boolean.

- [x] `C_Scenario.ShouldShowCriteria()` (Retail, PTR, Forever; INFERRED: Mists) returns one boolean, true by default, unaffected by scenario presence.
- [x] `A_Admin.SetScenarioCriteriaShown(shown)` stores the flag and fires `SCENARIO_CRITERIA_SHOW_STATE_UPDATE(shown)`.
**VERIFIED (native registration):** The nine-member list above applies only to the inspected Retail and Forever builds. **VERIFIED (PTR 70493 simulator baseline):** The selected `Blizzard_ScenarioObjectiveTracker.lua` calls `GetInfo` and `GetStepInfo` at lines 183 and 202. The temporary readers stayed inactive after both supplied stage updates, even though `C_ScenarioInfo` reported the new state.

**INFERRED (PTR 70493 reuse, not native PTR evidence):** `C_Scenario.GetInfo`, `GetStepInfo`, and `IsInScenario` share the Retail and Forever readers in [`src/c_api/c_scenario_info/tracker.rs`](../../src/c_api/c_scenario_info/tracker.rs). `A_Admin.SetScenarioCriteria` makes the supplied `stepID` current. `IsInScenario()` returns `true`; `GetInfo()` returns 13 values, including the supplied scenario name at result 1, the current stage at result 2, and the number of stored stages at result 3. `GetStepInfo()` returns 12 values for that stage, with its supplied title, description, and criteria count at results 1–3. The original tracker uses the scenario name and stage title for its header and stage label.

**VERIFIED (PTR 70493 simulator baseline; preserved inactive contract):** `IsInScenario()` returns one `false`; `GetInfo()` returns exactly `(nil, 0, 0, 0, nil, nil, nil, 0, 0, 0, nil, "evergreen-scenario", 0)`; `GetStepInfo()` returns exactly `(nil, 0, 0, false, false, 0, 0, 0, 0, false, false)` (11 values). [`tests/challenge_mode_run.rs`](../../tests/challenge_mode_run.rs) covers both supplied tracker transitions in `original_scenario_tracker_reads_supplied_scenario_and_step` and the inactive tuples in `ptr_scenario_empty_outputs_are_preserved`.

**INFERRED (Retail, PTR, Forever simulator contract):** During an active scenario, `C_Scenario.GetStepInfo()` and `C_Scenario.GetStepInfo(nil)` return the current step. An explicit `stepID` returns the stored step with that ID, including a bonus step, without changing the current step. If the requested step is not stored, the call returns the profile's empty tuple: 11 values on PTR as shown above, or 12 on Retail and Forever with nil at positions 2, 9 and 12. It does not return the current step instead or change which step is current.

**VERIFIED (Blizzard Lua consumer, not native behavior):** The original `Blizzard_ObjectiveTracker/Blizzard_BonusObjectiveTracker.lua:100,245,272` passes `bonusStepIndex` to `C_Scenario.GetStepInfo`. Line 100 reads the criteria count; lines 245 and 272 also read the step text and flags. These calls support the inferred lookup contract but do not establish native semantics.

Simulator test: [`tests/challenge_mode_run.rs`](../../tests/challenge_mode_run.rs), `scenario_get_step_info_returns_explicit_current_and_unknown_steps`, checks distinct stored steps, omitted and nil arguments, selected results for an unknown ID, and preservation of the current step.

**VERIFIED (simulator publication):** `C_ScenarioInfo.GetScenarioIconInfo` remains Retail and Forever only.

**VERIFIED (native registration):** `pr46-49-decomp-answers.md:341–353` records `C_Scenario.TreatScenarioAsDungeon`, `GetProvingGroundsInfo`, `GetBonusSteps`, `GetBonusStepRewardQuestID`, and `GetSupersededObjectives` in Forever 1.60.1.70707 and Retail 12.1.5.70688. The [scenario presentation contract](scenario-presentation.md#forever-160170707-reader-contract) specifies the Forever-only extension of these five existing Retail readers. **INFERRED (supplied behavior):** Forever uses the same supplied inputs as Retail, but returns `0` for no bonus-step reward because the selected bonus tracker checks for `0` before using the quest ID; Retail preserves `nil`. This extension does not add the five readers to PTR or provide full reward or alert support.

## Party restrictions

INFERRED: Retail and Forever `C_PartyInfo.ChallengeModeRestrictionsActive` returns whether a supplied challenge run is active, including the reset/completion transitions. This is a party-menu policy, not an addon communication restriction override. `PartyInfoDocumentation.lua:54` declares the Boolean on both profiles.

### Reset request

VERIFIED: Retail and Forever `ChallengeModeInfoDocumentation.lua:282,310` declare reset eligibility and reset. Retail `Blizzard_UnitPopupShared/UnitPopupSharedButtonMixins.lua:1173–1187` uses eligibility, and `Blizzard_StaticPopup_Game/GameDialogDefs.lua:655` requests reset. INFERRED: `A_Admin.SetChallengeModeResettable(bool)` supplies the local permission; Reset clears the current simulated run via the existing reset event only when eligible. Clearing or completing a run clears the supplied permission. Native server acceptance and eligibility criteria UNKNOWN. Test: `blizzard_unit_popup_shared_loads::original_challenge_reset_menu_and_dialog`.
