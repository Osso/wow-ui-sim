# Retail War Mode, inspect rating records and rated-spec summaries

## War Mode

- [ ] `C_PvP.ArePvpTalentsUnlocked()` reads player presence and the level compared with the existing simulator unlock threshold.
- [ ] `C_PvP.CanToggleWarModeInArea()` reads the supplied area eligibility. `CanToggleWarMode(enable)` also considers player level, combat and instance state. Disabling permits a rest area.
- [ ] `C_PvP.ToggleWarMode()` and `C_PvP.SetWarModeDesired(enable)` check eligibility for the requested direction and change the simulator's desired state only when eligible. `IsWarModeActive()` remains independent. Neither setter dispatches `PLAYER_FLAGS_CHANGED` (clean-room 2026-12-20 item 17). `A_Admin.SetWarModeObservation(area, active, desired, rewardPercentage?)` supplies phase, area and reward observations and reports the observation to the UI.
- [ ] Retail and Forever both declare `SetWarModeDesired` in `PvpInfoDocumentation.lua:1216`. Native same-value server delivery is UNKNOWN. The simulator does not apply a delta gate to either request. Exact eligibility inputs and the timing of desired-state updates remain INFERRED; R88h150 verifies the distinction between desired and active in Retail 70783. The original `Blizzard_PlayerSpells/PvPTalents/Blizzard_WarmodeButtonTemplate.lua:116–163` gates click and hover behavior. Forever loads that template, but its Camelot talent frame has no War Mode button.

## Inspected ratings

- [ ] `GetInspectHonorData()` and `GetInspectArenaData(bracket)` publish supplied observations for the inspected GUID. An absent reply returns neutral numeric positions (INFERRED). R88h150 verifies seven honor positions and five arena positions for bracket 1–9 in Retail 70688, zero results for an out-of-range integer, and literal zeros in honor positions 2 and 4.
- [ ] `C_PaperDollInfo.GetInspectRatedBGData()`, `GetInspectRatedSoloShuffleData()`, and `GetInspectRatedBGBlitzData()` return new tables projected from common bracket records 4, 7 and 9, respectively (VERIFIED for native 70688, R88h150). Missing observations yield neutral records (INFERRED). `A_Admin.SetInspectRatings(unit, json)` replaces the named GUID's map of bracket IDs to rating, played/won, weeklyPlayed/weeklyWon, and roundsPlayed/roundsWon fields.
- [ ] The original `Blizzard_InspectUI/Mainline/InspectPVPFrame.lua:71–112` displays independently supplied honor, rated BG, arena, shuffle and Blitz records. Retail declarations: `PaperDollInfoDocumentation.lua:128,137,146`. The mapping of the common record's played/won fields to games is INFERRED. R88h145 applies to Forever honor; Retail has its own verified arity.

## Personal rated specialization summaries

- [ ] `C_PvP.GetPersonalRatedSoloShuffleSpecStats()` and `GetPersonalRatedBGBlitzSpecStats()` each return either nil (no observation) or a table with the weekly and season most-played spec IDs and corresponding rounds or games counts. `A_Admin.SetRatedPvpSpecStats(shuffleWeeklySpec, shuffleWeeklyRounds, shuffleSeasonSpec, shuffleSeasonRounds, blitzWeeklySpec, blitzWeeklyGames, blitzSeasonSpec, blitzSeasonGames)` replaces both independent observations.
- [ ] The original `Blizzard_PVPUI/Mainline/Blizzard_PVPUI.lua:1654–1662` shows those counts on its tooltip. The supplied summary policy is **INFERRED**; the population and tie selection rules are unknown (R88h150). The 70783 summary structure and visibility behavior are VERIFIED. Retail declarations: `PvpInfoDocumentation.lua:498,507`.
