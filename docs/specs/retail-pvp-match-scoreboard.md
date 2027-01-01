# Retail PvP match scoreboard and personal rating

The selected Retail scoreboard and results panel display the supplied match roster, match policies, and rating reply. They use the same snapshot model as the [Forever scoreboard](forever-battleground-scoreboard.md).

## What it must do

- [ ] `A_Admin.SetBattlefieldScoreboard` replaces the stage, team and score rows, stat columns, display policies, optional personal rated record, local arena faction and skirmish status. Omitted rows disappear; no roster or rated record is fabricated.
- [ ] `C_PvP.GetScoreInfo` and `GetNumBattlefieldScores` share the one-based visible list controlled by `SetBattlefieldScoreFaction`. INFERRED: `GetScoreInfoByPlayerGuid` identifies the full roster independently of that presentation filter. A missing row returns nil.
- [ ] `C_PvP.GetTeamInfo` returns the selected zero-based team. `GetMatchPVPStatColumns`, `CanDisplayDeaths`, `CanDisplayHonorableKills`, and `DoesMatchOutcomeAffectRating` display the supplied header data and policies. `IsBrawlSoloRBG`, `IsBrawlSoloShuffle`, and `IsArenaSkirmish` classify the supplied current match.
- [ ] INFERRED: an arena or battleground match that affects the rating and is no brawl is rated. From this and the arena, solo shuffle and solo battleground flags follow `IsRatedMap` (without the solo battleground, as `PVPMatchUtil.ModeUsesPvpRatingTiers` asks for it apart), `IsRatedArena`, `IsRatedBattleground`, `IsRatedSoloShuffle`, `IsRatedSoloRBG`, `IsSoloRBG` and `IsMatchConsideredArena` (each arena). The scoreboard then shows the matchmaking value.
- [ ] `C_PvP.GetPVPActiveMatchPersonalRatedInfo` returns the optional personal rating reply. The original results panel chooses the local player's score row by GUID and displays the rating delta and supplied tier.
- [ ] Retail active-match score fields are secret except fields annotated `NeverSecret` in the generated declaration; the nested stat value is secret, its identifier and label are not. Forever retains the declared public `gender` and `honorLevel` fields. Completed match records are ordinary values.
- [ ] `RequestBattlefieldScoreData`: see [score request](named-script-functions.md). INFERRED: `GetBattlefieldArenaFaction` uses the supplied match faction; before it is supplied, it derives the faction from the player's race.

- [ ] INFERRED: Clicking the Damage Done header changes the original row order to descending, then ascending. Forever allows the active scoreboard to sort; Retail keeps its existing live-sort restriction. VERIFIED: Both selected `Blizzard_PVPMatch/PVPMatchTable.lua:35–41` consumers forward the sort key. VERIFIED (R88h174): after selecting damage from reset, ties follow kills, deaths, contribution points, and name. A second click reverses the primary key, not the tie keys.

## How it works

- VERIFIED: Retail 70783 `Blizzard_PVPMatch.toc:4–8` selects the standard scoreboard and results XML; `PVPMatchScoreboard.lua:40–88,107–129`, `PVPMatchUtil.lua:25–33,128–149`, `PVPMatchTable.lua:331–475`, and `PVPMatchResults.lua:427–448,510–527` read the exposed match state.
- VERIFIED: Retail `Blizzard_APIDocumentationGenerated/PvpInfoDocumentation.lua:29,38,100,431,470,717,733,784,942,951,1612–1624,1734–1743,1769–1787,1846–1895` declares the ten C namespace functions, enum and structures. The five legacy globals have signatures inferred from the original selected consumers. Forever 70707 has equivalent declarations at the same function lines, with its score structure at 1856–1905 and personal rated structure at 1779–1797.
- INFERRED: active stage range, snapshot lifetime, team and GUID lookup rules, and event coalescing retain or extend the existing Forever scenario model. Exact native server reply and phase timing are unknown.

## Implementation inventory

- `src/c_api/pvp_match_type/scoreboard.rs` — shared match snapshot, record projection and score refresh.
- `src/c_api/pvp_match_type.rs` — Retail and Forever registration and existing match flags.

## Tests asserting this spec

- `tests/visible_ui_pvp_match.rs::original_damage_header_reorders_the_populated_scoreboard` (Retail and Forever)

- `tests/api_gaps_49_scoreboard.rs` — Retail original scoreboard and personal rating panel, plus Forever snapshot and publication checks.
- `tests/forever_battleground_scoreboard.rs` — original Camelot scoreboard and faction filter preservation.

## Out of scope

- Live network requests, queue matchmaking, score sorting, match winner and post-match rewards.
