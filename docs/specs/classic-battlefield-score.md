# Battleground score window of the classic clients

Wrath, Mists, Era and Anniversary show the match of `A_Admin.SetBattlefieldScoreboard` in the stock `WorldStateScoreFrame`. They share the snapshot of the [Retail scoreboard](retail-pvp-match-scoreboard.md).

## What it must do

- [x] `GetBattlefieldScore(index)` returns name, killing blows, honorable kills, deaths, honor, faction, rank, race, class, class token, damage, healing, rating change and matchmaking rating of a row of the selected tab; no value for a missing row.
- [x] `GetNumBattlefieldStats`, `GetBattlefieldStatInfo(column)` and `GetBattlefieldStatData(index, column)` give the columns of the battleground. A player without a statistic has 0.
- [x] `GetBattlefieldTeamInfo(team)` returns name (nil without an arena team), rating, new rating, matchmaking rating and number of players. Retail, PTR and Forever have it too.
- [x] The tabs select all players, the Alliance or the Horde. The headers sort: first from high to low, then from low to high. `stat1` to `stat7` are the columns of the battleground.
- [x] `SetBattlefieldScoreFaction` sends `UPDATE_BATTLEFIELD_SCORE` at once. VERIFIED for Mists (clean-room answer 458), INFERRED for the others.
- [x] `InActiveBattlefield` is true inside a battleground or an arena; the window takes new scores only then.
- [x] INFERRED: `GetPVPRankInfo(rank, faction)` returns the client text `PVP_RANK_<rank>_<faction>` and the number of the badge, which is the rank minus 4. UNKNOWN: the native name of rank 0; the simulator gives "None".

## Known gaps

`GetBattlefieldInstanceRunTime` is always 0, so the window has no line with the elapsed time.

## Implementation inventory

- `src/c_api/pvp_match_type/scoreboard.rs`: snapshot, tab, sort order and requests.
- `src/c_api/pvp_match_type/scoreboard/classic_queries.rs`: rows, columns and teams as value lists.
- `src/lua_api/globals/real/combat_probes.rs`: `InActiveBattlefield`.
- `src/lua_api/globals/pvp_probes.rs`: `GetPVPRankInfo`.

## Tests asserting this spec

- `tests/classic_battlefield_score.rs`, `tests/mists_compat_bootstrap.rs`, `tests/wrath_world_trade/battlefield_score.rs`. The tabs and `GetPVPRankInfo` are tested on Mists, Era and Anniversary only.
