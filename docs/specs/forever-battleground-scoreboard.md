# Forever battleground scoreboard

The Camelot scoreboard shows the supplied battleground snapshot, not a fabricated roster. The same snapshot supports the [Retail scoreboard and personal rating](retail-pvp-match-scoreboard.md).

## What it must do

- [ ] `A_Admin.SetBattlefieldScoreboard` supplies stage, two team records in Horde/Alliance order, score rows in display order, optional stat columns, and optional column policies. `C_PvP.GetTeamInfo` and `C_PvP.GetScoreInfo` project the records.
- [ ] `RequestBattlefieldScoreData` emits `UPDATE_BATTLEFIELD_SCORE` at most every five seconds ([score request](named-script-functions.md)), so the board shows a new snapshot after that time. `GetNumBattlefieldScores` and `C_PvP.GetScoreInfo` share the faction filter used by the original tabs.

## How it works

- Forever `Blizzard_PVPMatch.toc:4–8,17–18` selects `Camelot/PVPMatchScoreboard.lua:34–120`, `Camelot/PVPMatchScoreboard.xml:92–120`, `PVPMatchUtil.lua:128–149`, and `PVPMatchTable.lua:377–475`.
- Forever 70707 `PvpInfoDocumentation.lua:29,38,100,431,717,784,942,951,1744,1856,1898` declares the C namespace projection and column policy; the three legacy globals are grounded in the selected original consumers.

## Implementation inventory

- `src/c_api/pvp_match_type/scoreboard.rs` owns the supplied match snapshot and notification state.

## Tests asserting this spec

- `tests/forever_battleground_scoreboard.rs` opens the original score panel, replaces the supplied snapshot, and selects the Alliance tab.

## Out of scope

- Live network requests, displaying rated arena results in Camelot, and scoreboard column sorting.
