# PvP flag requests

Retail, PTR and Forever. The state, the timer values and the event order are in [player commands](classic-player-commands.md).

- [ ] `C_PvP.SetPVP([enablePVP])` and `C_PvP.TogglePVP()` return zero values (VERIFIED, WM59; Retail `PvpInfoDocumentation.lua:1205-1214,1260-1264`). `SetPVP` uses Lua truth; omission and nil turn PvP off (INFERRED, WM35/WM59).
- [ ] A tainted caller is refused before the argument is read (VERIFIED, WM52).
- [ ] VERIFIED (WM59, clean-room answer 191): the native functions only submit a request, and the player-flags update from the server starts the five-minute deadline. INFERRED: the simulated server accepts each request at once. On sets the PvP flag; off keeps the flag and starts the countdown.

## Requests of the PvP window

All clients but Wrath. Source: answer 537 (VERIFIED on Mists and Retail, the other clients INFERRED).

- [ ] `RequestRatedInfo`, `RequestPVPRewards`, `RequestPVPOptionsEnabled` and `RequestRandomBattlegroundInstanceInfo` return no values. Each one has its own limit of 5 calls in 2 seconds; a call above the limit sends nothing.
- [ ] The answers come after the call: `PVP_RATED_STATS_UPDATE`, `PVP_REWARDS_UPDATE`, `PVP_TYPES_ENABLED` and `PVPQUEUE_ANYWHERE_SHOW`. INFERRED: the server answers each request, and the last event is the one for the battleground list.
- [ ] `PVP_TYPES_ENABLED` has five Booleans: war games, rated battlegrounds, rated arenas, Solo Shuffle and Battleground Blitz. INFERRED: the first three are true on Retail, PTR and Mists, the third one also on Anniversary, the last two on Retail and PTR.
- [ ] `PlayerIsPVPInactive(unit)` (all clients) is true for a unit with the aura 43681.

## Limits

- The simulator has no lost connection and no server refusal. Natively a request without a connection has no effect (VERIFIED, WM59).

## Implementation inventory

- `src/c_api/c_pvp/pvp_flag.rs`, `src/lua_api/globals/real/pvp_requests.rs`.

## Tests asserting this spec

- `tests/window_requests.rs`, `tests/pvp_request_consumers.rs`, `tests/classic_player_commands.rs`.
