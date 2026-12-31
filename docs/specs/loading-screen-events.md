# Loading screen events

`LOADING_SCREEN_ENABLED` and `LOADING_SCREEN_DISABLED` tell the UI that a loading screen
starts and ends. Both events and `PLAYER_LEAVING_WORLD` have no arguments, VERIFIED.

Source: clean-room answers 563 and 621 (Retail 12.1.5, Forever 1.60.1, Mists 5.5.4). PTR, Era,
Anniversary and Wrath have the same rules, INFERRED.

## What it must do

- [x] Login: `PLAYER_LOGIN`, `PLAYER_ENTERING_WORLD`, `LOADING_SCREEN_DISABLED`, all before
  the first `OnUpdate`. The order is INFERRED from the reload; the full native order is
  UNKNOWN. The UI does not hear `LOADING_SCREEN_ENABLED`: the client suppresses it, VERIFIED.
- [x] `/reload`: `LOADING_SCREEN_ENABLED`, `PLAYER_LEAVING_WORLD`, `PLAYER_LOGIN`,
  `PLAYER_ENTERING_WORLD`, `LOADING_SCREEN_DISABLED`, then the `OnUpdate` pass of that frame,
  VERIFIED. The old UI hears the first two events and the new UI hears the others, INFERRED.
- [x] A reload before world entry sends neither `LOADING_SCREEN_ENABLED` nor
  `PLAYER_LEAVING_WORLD` (simulator policy).
- [x] Logout and exit: no loading screen event. VERIFIED: the logout sequence to character
  selection has no `LOADING_SCREEN_ENABLED` step. The order at process exit is UNKNOWN.
- [ ] Instance change: `LOADING_SCREEN_ENABLED` before `PLAYER_LEAVING_WORLD`, and
  `LOADING_SCREEN_DISABLED` after `PLAYER_ENTERING_WORLD`, INFERRED. The simulator has no
  instance change: `A_Admin.SetInstanceInfo` changes only the data.

The place of the other events of the old UI (`ADDONS_UNLOADING`, `PLAYER_LOGOUT`, and
`PLAYER_REGEN_ENABLED` on Wrath) comes from [session finalization](session-finalization.md).
The login events after `LOADING_SCREEN_DISABLED`, for example `BAG_UPDATE_DELAYED`, keep their
order; their native place relative to it is UNKNOWN.

## Tests

`tests/loading_screen_events.rs` (consumers) and `src/lua_api/env_lifecycle_tests.rs` (order over
login, reload and close).
