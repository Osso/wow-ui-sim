# Wrath script globals

Wrath gives a running script its values in global variables, beside the function arguments. Stock code reads them: `ChatFrame.lua:2805,2825,2831,2898` (`arg13`) and `Blizzard_CombatLog.lua:3371` (`this`).

## What it must do

- [ ] While a script runs, `this` is its frame. For `OnEvent`, `event` is the event name and `arg1`, `arg2`, ... are the values after it. For other scripts `arg1`, `arg2`, ... are the values after the frame. VERIFIED that the globals exist: the public API change notes of patch 4.0.1 remove `this`, `event`, `arg1`, .... INFERRED: that each script type sets them.
- [ ] Only the values that the script has are set. INFERRED; UNKNOWN: what a nested script with fewer values shows in the higher `argN` (here: the values of the outer script).
- [ ] After the script, also after an error, the globals have their earlier values. INFERRED.
- [ ] The values are written without a taint source, so a stock reader stays secure. An earlier addon value returns with its source. INFERRED.
- [ ] No other client has these globals.
- [ ] Names go up to `arg32` (simulator limit).

## Implementation inventory

- `crates/sim-base/src/lua_api/script_helpers/script_globals.rs` — set and put back.
- `src/lua_api/script_helpers.rs` — `call_as_running_script`, the one place that every dispatched script passes.

## Tests asserting this spec

- `tests/wrath_script_globals.rs`
- `tests/wrath_battle_net_friends.rs` — the stock chat line of a Battle.net whisper.

## Known gaps

- [ ] `OnLoad` of a FontString, Texture, Animation and AnimationGroup from XML is called from Lua, not dispatched, so it does not set the globals.
- [ ] A handler that Lua calls itself, for example through `GetScript()`, sees the globals of the script that is running.
