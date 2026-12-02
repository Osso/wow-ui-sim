# Retail War Mode, inspect rating records and rated-spec summaries

## War Mode

- [ ] `C_PvP.ArePvpTalentsUnlocked()` reads player presence and the level compared with the existing simulator unlock threshold.
- [ ] `C_PvP.CanToggleWarModeInArea()` reads the supplied area eligibility. `CanToggleWarMode(enable)` also considers player level, combat and instance state. Disabling permits a rest area.
- [ ] `C_PvP.ToggleWarMode()` changes desired state only on an eligible request, and dispatches `PLAYER_FLAGS_CHANGED`; `IsWarModeActive()` remains independent. `A_Admin.SetWarModeObservation(area, active, desired)` supplies phase and area observations.
- [ ] These rules are **INFERRED**; R88h150 requested. Retail 70783 declarations: `Blizzard_APIDocumentationGenerated/PvpInfoDocumentation.lua:11,76,91,1125,1265`. The original `Blizzard_PlayerSpells/PvPTalents/Blizzard_WarmodeButtonTemplate.lua:116–163` gates click and hover behavior. Camelot uses a different talent frame; its missing entries remain.

## Inspected ratings

- [ ] `GetInspectHonorData()` and `GetInspectArenaData(bracket)` publish supplied observations for the inspected GUID. An absent reply returns neutral numeric positions. The arena index is one-based.
- [ ] `C_PaperDollInfo.GetInspectRatedBGData()`, `GetInspectRatedSoloShuffleData()`, and `GetInspectRatedBGBlitzData()` return separate tables with the documented rating and games/rounds fields. Missing observations yield neutral records. `A_Admin.SetInspectRatings(unit, json)` replaces the named GUID's reply.
- [ ] The original `Blizzard_InspectUI/Mainline/InspectPVPFrame.lua:71–112` displays independently supplied honor, rated BG, arena, shuffle and Blitz records. Retail declarations: `PaperDollInfoDocumentation.lua:128,137,146`. Legacy query shapes in Retail are **INFERRED** (R88h150 requested); R88h145 applies to Forever honor and does not establish Retail parity.

## Personal rated specialization summaries

- [ ] `C_PvP.GetPersonalRatedSoloShuffleSpecStats()` and `GetPersonalRatedBGBlitzSpecStats()` each return either nil (no observation) or a table with the weekly and season most-played spec IDs and corresponding rounds or games counts. `A_Admin.SetRatedPvpSpecStats(shuffleWeeklySpec, shuffleWeeklyRounds, shuffleSeasonSpec, shuffleSeasonRounds, blitzWeeklySpec, blitzWeeklyGames, blitzSeasonSpec, blitzSeasonGames)` replaces both independent observations.
- [ ] The original `Blizzard_PVPUI/Mainline/Blizzard_PVPUI.lua:1654–1662` shows those counts on its tooltip. The supplied summary policy is **INFERRED**; the population and tie selection rules are unknown (R88h150). Retail declarations: `PvpInfoDocumentation.lua:498,507`.
