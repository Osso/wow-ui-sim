# Old globals of Wrath

The stock 3.3.5 files call globals that later clients do not have. All are Rust functions; no Lua
bootstrap is left on Wrath.

## What it must do

- [ ] `sin`, `cos`, `tan`, `asin`, `acos`, `atan` and `atan2` take or give degrees (INFERRED); the other math and string names are the library functions. `PI` is a number.
- [ ] `GetVideoCaps` gives seven capabilities; the hardware cursor box stays enabled.
- [ ] `GetCVarMin` and `GetCVarMax` give nothing (INFERRED), so a slider takes the limits of its option row.
- [ ] `SetMultisampleFormat(index)` writes `gxMultisample`; `GetCurrentMultisampleFormat` reads it. The formats and refresh rates are INFERRED.
- [ ] `SetTerrainMip(1)` is full detail and writes `terrainMipLevel` 0 (INFERRED).
- [ ] The client creates the player arrows of the world map and the zone map. `Position`, `Show` and `UpdateWorldMapArrowFrames` move, show and turn them. A texture replaces the model (INFERRED).
- [ ] `GetMultiCastBarOffset` gives 6: the totem bar has the action slots 133-144 (INFERRED).
- [ ] `CanQueueForWintergrasp` is 1 from 15 minutes before the battle until its end (INFERRED).
- [ ] `SearchLFGJoin(typeID, lfgID)` selects the raid that `SearchLFGGetJoinedID` gives.

## Not modeled

Voice chat, help tickets, listings of other players, score rows at the top of the screen, map pings.
These calls give the answer of a client without the service.

## Implementation inventory

- `src/lua_api/globals/real/wrath_globals/{standard_names,video_options,interface_options}.rs`
- `src/lua_api/globals/real/wrath_map_arrows.rs`
- `crates/sim-loading/src/lua_api/workarounds/permanent/wrath_absent_services.rs`

## Tests asserting this spec

- `tests/wrath_old_globals.rs`
