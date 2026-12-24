# Wrath PvP frame

## What it must do

The honor and Battlegrounds tabs open without a Lua error and queue the selected battleground.

- [x] VERIFIED (FrameXML `PVPBattlegroundFrame.lua:241-252`): the Battlegrounds tab works without a missing function.
- [x] INFERRED: `JoinBattlefield(0)` queues the battleground that `RequestBattlegroundInstanceInfo` last named, so the list marks it and the minimap menu names it.
- [x] UNVERIFIED: the list holds Warsong Gulch, Arathi Basin, Eye of the Storm, Alterac Valley, Strand of the Ancients and Isle of Conquest.
- [ ] `IsPVPTimerRunning`, `GetPVPTimer` and `GetBattlefieldWinner` read the shared PvP state. VERIFIED consumer of the last: `WorldStateFrame.lua:311`, for each system message.
- [x] UNVERIFIED: arena season 8 (previous 7).

## Not modeled

- Arena teams and their rosters; the battlemaster window (`BattlefieldFrame`).
- The queue does not pop; no port dialog, instance list or scoreboard.
- Wintergrasp: `GetWintergraspWaitTime` gives nil, which the frame accepts, and the queue is closed; battleground descriptions.

## Implementation inventory

- `src/lua_api/globals/pvp_probes.rs`, `battlefield_verbs.rs`, `real/wrath_legacy.rs`.
- `src/wrath/compat_bootstrap.lua`.

## Tests asserting this spec

- `tests/wrath_social_frame.rs`, `tests/battlefield_lfg_probes.rs`.
