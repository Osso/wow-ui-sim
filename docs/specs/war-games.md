# War games

The third button of the Mists PvP window lists the war games (`Blizzard_PVPUI/Mists/Blizzard_PVPUI.lua:929-1150`). Native rules: clean room answer 534, VERIFIED for Mists 5.5.4 unless a line says otherwise.

## What it must do

- [ ] `UpdateWarGamesList()` rebuilds the list from the `BattlemasterList` rows with flag `0x08` whose first map has a `PVPDifficulty` bracket for the player level. A map without brackets uses the level range of the row. Before the first call the list is empty.
- [ ] Order: header and rows of the battlegrounds, then of the arenas. A group without rows has no header. In a group: fewest players, then ID; rows 6 and 32 last. An arena is listed only when row 6 links its first map.
- [ ] `GetWarGameTypeInfo(index)`: a header gives three values: `"header"`, 3 or 4, collapsed. A row gives ten: name, 0 or 1 (arena), false, ID, fewest and most players, random, icon, short and long description. Other indices give no value.
- [ ] A collapsed group keeps only its header.
- [ ] The selection is the ID of a row. `GetSelectedWarGameType()` gives its index in the visible list, or 0.
- [ ] `StartWarGame(unit, name)` sends a request without a local event. Without the unit it gives the error `ERR_GENERIC_NO_TARGET`.
- [ ] `WarGameRespond(accept)` gives no local event.
- [ ] Retail, PTR, Forever, Era and Anniversary have the same functions with the rows of their own tables. INFERRED from the Mists rules; no stock code of these clients shows the list.
- [ ] Retail, PTR and Forever number the kinds 3 and 4 in the table. INFERRED: the second value of a row is that number.
- [ ] `StartSoloShuffleWarGameByName` and `StartSpectatorSoloShuffleWarGame` (Retail, PTR, Forever) send a request without a local event (INFERRED).
- [ ] `/wargame` and `/spectatorwargame` run without an error (INFERRED: no local event).
- [ ] Retail, PTR and Forever (clean-room answer 651f): `CanInitiateWarGame(index)` gives a Boolean and the fewest and most players of the row; a header, a missing row and a bad argument give false, 0, 0 without an error. INFERRED: the leader of a group with a permitted size can start the game. `GetWarGameQueueStatus()` gives no value and `IsWargame()` false, because no war game is queued or in progress.

## Implementation inventory

- `tools/gen_battlegrounds.py` writes `crates/sim-data-profile/data/blizzard/war_games_<client>.rs` for each client but Wrath.
- `src/lua_api/globals/real/war_games.rs`

## Limits

- The window compares the second value of a row with 4 to find an arena; the native value is 1. So the stock window shows an arena as "5v5".
- The player condition of a row is not evaluated ([same limit](battleground-list.md)).
- No server answers a request. The errors `ERR_WARGAME_REQUEST_FAILURE` and `ERR_BATTLEGROUND_NOT_ENABLED` are not modeled.
- The start button needs a target that leads another group; the simulator has no such target.
- INFERRED: a selection of a header or of no row changes nothing; a new list keeps the collapsed groups.

## Tests

`tests/mists_windows.rs`, `tests/forever_panel_state.rs`
