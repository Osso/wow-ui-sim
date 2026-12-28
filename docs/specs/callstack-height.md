# Callstack height

VERIFIED (clean-room answer 30, Retail and Forever): `GetCallstackHeight` counts both Lua and native frames but excludes the current native call. A direct call from a top-level chunk gives 1. VERIFIED for both builds (clean-room answer 28): global `GetSourceLocation()` reports `<raw source>:<line>` of the direct caller, so the leading `@` of a file stays.

## What it must do

- [x] Report a greater value inside a nested Lua call than at the shallower call site.
- [x] Give 1 in a top-level chunk, one more for each Lua function that is not a tail call, and one more for `pcall`.
- [x] VERIFIED (answer 30): give 3 in an `OnShow` that a top-level chunk starts with `Show`, and 1 in an idle `OnEvent`. A script call adds no frame of its own.
- [x] VERIFIED (answer 408, Retail, PTR, Forever and Mists; INFERRED on the other clients): call the error handler for a script error before the unwind, so that `debugstack` in the handler shows the failing function. A handler that fails is not called again.
- [x] INFERRED: the handler runs under its own time limit, so that a script stopped by its limit is reported and an endless handler ends too. UNKNOWN: the native taint of the handler; here it is the taint of the script's caller.
- [x] VERIFIED (answer 408, Retail, PTR, Forever and Mists): `xpcall(f, handler, ...)`, `securecall` and `securecallfunction` put one frame between the caller and `f`. `xpcall` passes all further arguments to `f`. Its handler runs before the unwind, 1 above a runtime error and 2 above `error()`, and gets its own errors until the call depth limit ends it. INFERRED: the error value is then `error in error handling`, also for a handler that is no function.
- [ ] **INFERRED (Retail and Forever):** Store a supplied error frame height until the caller clears it with `nil`. Return `nil` when no override is set. The original `Blizzard_ScriptErrors` handler must report locals from the selected frame, not from a fixed depth or the other active frame.
- [ ] **VERIFIED (pinned declarations and consumers):** `FrameScriptDocumentation.lua:189–195,480–487` declares a nilable height. `Blizzard_SharedXMLBase/ErrorUtil.lua:1–5,17–25` sets and clears the height. `Blizzard_ScriptErrors/Blizzard_ScriptErrors.lua:48–63` uses it to select the frame to report.

## How it works

- [Lua API system](../wiki/systems/lua-api.md)

## Implementation inventory

- `src/lua_api/script_helpers.rs` — script calls and the error report before the unwind.
- `src/lua_api/globals/real/debug_environment.rs` — Retail and Forever call-frame query.
- `src/lua_api/workarounds/temporary/debug_environment_defaults.rs` — legacy-profile fallback.

## Tests asserting this spec

- `tests/callstack_height.rs`
- `tests/error_report_before_unwind.rs`
- `tests/xpcall_handler.rs`
- `tests/wowless_debug_math.rs` — source location and protected calls.
- `tests/workaround_consumer_models.rs` — original `Blizzard_ScriptErrors` consumer with two selected frames.

## Known gaps (current cycle)

- [x] VERIFIED (W16): `GetSourceLocation()` returns no values when the requested frame is absent. VERIFIED: a native caller gives `=[C]:-1`.
- [ ] The text at 200 nested calls is `stack overflow`, and the client has `C stack overflow` (VERIFIED, answer 408). The text comes from rilua (`vm/execute.rs`, `check_stack_overflow`).

## Out of scope

- Automatic capture by the native runtime error dispatcher, coroutine isolation, and error text formatting are UNKNOWN or outside the explicit-height model.
