# Callstack height

VERIFIED (clean-room answer 30, Retail and Forever): `GetCallstackHeight` counts both Lua and native frames but excludes the current native call. A direct call from a top-level chunk gives 1. VERIFIED for both builds (clean-room answer 28): global `GetSourceLocation()` reports `<raw source>:<line>` of the direct caller, so the leading `@` of a file stays.

## What it must do

- [x] Report a greater value inside a nested Lua call than at the shallower call site.
- [ ] Give 1 in a top-level chunk, one more for each Lua function that is not a tail call, and one more for `pcall`.
- [ ] VERIFIED (answer 30): give 3 in an `OnShow` that a top-level chunk starts with `Show`, and 1 in an idle `OnEvent`. A script call adds no frame of its own.
- [ ] In a script that a C method starts, level 2 is that method and level 3 its Lua caller. `getfenv(2)` gives `_G`, `setfenv(2, {})` raises `'setfenv' cannot change environment of given object`, and `setfenv(3, {})` changes the caller (VERIFIED for `OnAttributeChanged` on Retail, Forever and Mists, clean room 472; INFERRED for `OnShow`, `OnValueChanged` and the other clients).
- [ ] VERIFIED (answer 408, Retail, PTR, Forever and Mists; INFERRED on the other clients): call the error handler for a script error before the unwind, so that `debugstack` in the handler shows the failing function. A handler that fails is not called again.
- [ ] INFERRED: the handler runs under its own time limit, so that a script stopped by its limit is reported and an endless handler ends too. UNKNOWN: the native taint of the handler; here it is the taint of the script's caller.
- [ ] VERIFIED (answer 408, Retail, PTR, Forever and Mists): `xpcall(f, handler, ...)`, `securecall` and `securecallfunction` put one frame between the caller and `f`. `xpcall` passes all further arguments to `f`. Its handler runs before the unwind, 1 above a runtime error and 2 above `error()`, and gets its own errors until the call depth limit ends it. INFERRED: the error value is then `error in error handling`, also for a handler that is no function.
- [ ] VERIFIED (answer 408, Retail, PTR, Forever and Mists; INFERRED on Era and Anniversary): while the `seterrorhandler` function runs, `GetErrorCallstackHeight()` is the height of the innermost Lua function that is no main chunk, or 0 without one. A frame of the client is between the failing function and the handler, so the handler is 2 above a runtime error and 3 above `error()`. INFERRED: the same for a timer callback.
- [ ] VERIFIED (answer 408): a height that `SetErrorCallstackHeight` stored is neither replaced nor cleared by an error. Otherwise the value is `nil` before and after the handler, and in an `xpcall` handler. `Blizzard_SharedXMLBase/ErrorUtil.lua` stores it for its own reports.
- [ ] A stack overflow in a script reaches the error handler once, and the caller continues. The report of an error near the limit of 200 nested calls uses the 25 levels that the VM keeps for error handlers. INFERRED from Lua 5.1, which does not lower its call counter before the handler runs.
- [ ] The stock `Blizzard_ScriptErrors` handler reports the stack and the locals of the failing function, or of the selected frame.

## How it works

- [Lua API system](../wiki/systems/lua-api.md)

## Implementation inventory

- `src/lua_api/script_helpers.rs` — script calls and the error report before the unwind.
- `crates/sim-system/src/lua_api/globals/real/debug_environment.rs` — the height functions; `GetSourceLocation` on Retail and Forever.
- `src/lua_api/workarounds/temporary/debug_environment_defaults.rs` — Lua defaults for Wrath, which has no stock caller of the height functions.

## Tests asserting this spec

- `tests/callstack_height.rs`
- `tests/error_report_before_unwind.rs`
- `tests/xpcall_handler.rs`
- `tests/wowless_debug_math.rs` — source location and protected calls.
- `tests/workaround_consumer_models.rs` — original `Blizzard_ScriptErrors` handler with ordinary errors and with two selected frames.

## Known gaps (current cycle)

- [ ] VERIFIED (W16): `GetSourceLocation()` returns no values when the requested frame is absent. VERIFIED: a native caller gives `=[C]:-1`.
- [ ] The text at 200 nested calls is `stack overflow`, and the client has `C stack overflow` (VERIFIED, answer 408). The text comes from rilua (`vm/execute.rs`, `check_stack_overflow`).
- [ ] At the 100th error, the client makes one more handler call with the text of `ERROR_SCRIPT_EXECUTION_HALT` and no height (VERIFIED, answer 408).

## Out of scope

- Heights in coroutines are UNKNOWN.
