# PvP flag requests

Retail, PTR and Forever. The state, the timer values and the event order are in [player commands](classic-player-commands.md).

- [ ] `C_PvP.SetPVP([enablePVP])` and `C_PvP.TogglePVP()` return zero values (VERIFIED, WM59; Retail `PvpInfoDocumentation.lua:1205-1214,1260-1264`). `SetPVP` uses Lua truth; omission and nil turn PvP off (INFERRED, WM35/WM59).
- [ ] A tainted caller is refused before the argument is read (VERIFIED, WM52).
- [ ] VERIFIED (WM59, clean-room answer 191): the native functions only submit a request, and the player-flags update from the server starts the five-minute deadline. INFERRED: the simulated server accepts each request at once. On sets the PvP flag; off keeps the flag and starts the countdown.

## Limits

- The simulator has no lost connection and no server refusal. Natively a request without a connection has no effect (VERIFIED, WM59).

## Implementation inventory

- `src/c_api/c_pvp/pvp_flag.rs`.

## Tests asserting this spec

- `tests/pvp_request_consumers.rs`, `tests/classic_player_commands.rs`.
