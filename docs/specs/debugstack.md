# debugstack

`debugstack([coroutine,] [level [, top [, bottom]]])` gives the call stack as text, one line for each frame. The stock error window shows this text (`Blizzard_ScriptErrors.lua:59`).

Evidence: the clean-room answers 374 and 408 for the place of the function and the order in an error. The text format has no native proof: INFERRED from the Lua 5.1 `debug.traceback` and from addons that read file paths from the text.

## What it must do

- [ ] Every client has the function in `_G`. VERIFIED (answer 374, Retail, PTR, Forever and Mists): the secure environment does not have it.
- [x] Level 1, the default, is the caller. With a coroutine the default is level 0, its last called function. A level that does not exist gives an empty string.
- [x] Show the first `top` frames (12) and the last `bottom` frames (10). `...` replaces the frames between them when there are at least two.
- [x] A line is `[FILE]:LINE: in function 'NAME'`, `[C]: in function 'NAME'`, `[FILE]:LINE: in main chunk` or `[FILE]:LINE: in function <FILE:LINE>`.
- [x] A change of the `debug` table has no effect on the function.

## How it works

- [Callstack height](callstack-height.md): which level the stock error handler asks for.
- [debuglocals](debuglocals.md)

## Implementation inventory

- `crates/sim-system/src/lua_api/globals/real/debug_stack.rs`

## Tests asserting this spec

- `tests/error_handler_semantics.rs`: the `debugstack_*` tests.
- `src/loader/tests/wow_api_globals/startup_globals.rs`: file locations.

## Known gaps (current cycle)

- [ ] UNKNOWN: secret values in the result when the caller cannot read the frames (patch 12.0.7 notes).
- [ ] UNKNOWN: the native length limit of the text.
