# debuglocals

`debuglocals(level)` gives the locals and upvalues of a function on the call stack as text. The stock error window shows this text.

Evidence: clean-room answer 408, part 4. VERIFIED on Retail, PTR, Forever and Mists unless a line says otherwise. Era and Anniversary are INFERRED from Mists. Wrath is not covered and keeps a Lua version with its own text.

## What it must do

- [x] Convert the level to a number. No level, or a level below 1, is 1. A level that does not exist gives an empty string.
- [x] Leave out each value that is a function or userdata when the first argument is true in Lua terms, so for each number. Without an argument, or with `nil` or `false`, show them. The second argument is not read, although the documentation names it `skipFunctionsAndUserdata`. Keys are not filtered.
- [x] Write one `name=value` line for each local, then for each upvalue. INFERRED: an unnamed stack slot has the name `(*temporary)`.
- [x] Cut the result at 4095 characters, with no mark.
- [x] Values: `nil`, `true`, `false`; whole numbers as integers, others with six decimals, `Infinite` without a sign, `NaN`; `"text"` without escapes and cut at the first line break; `<userdata>`; `<thread>`; `<function> defined SOURCE:LINE`, for a native function `=[C]:-1`. INFERRED: a whole number outside the 64-bit range has six decimals.
- [x] A table is `<table>`, then its entries in braces, one ` key=value` line each, in `next()` order. Only one level is expanded. Without a visible entry there are no braces.
- [x] A number key has the number format, a string key is written as it is, another key is its type name. INFERRED: a string key that converts to a number has the number format.
- [x] A frame shows `NAME <SOURCE:LINE>` in place of `<table>`. INFERRED: the name is the debug name, and the source is `GetSourceLocation()`.
- [x] The string result of a `ToDebugString` function replaces `<table>` or the frame text; another result gives no text. An error in it goes to the error handler. On Mists it leaves `debuglocals`. INFERRED: only a field of the table itself counts, not one of a metatable.
- [x] A value that the caller cannot access is `<secret TYPE>`. An accessible secret has the prefix `<secret>`. Other texts are `<secret table>` and `<forbidden table>`; these are not expanded.

## How it works

- [Callstack height](callstack-height.md) — which level the stock error handler asks for.

## Implementation inventory

- `crates/sim-system/src/lua_api/globals/real/debug_locals.rs`
- `src/lua_api/workarounds/temporary/debug_environment_defaults.rs` — the Lua version for Wrath.

## Tests asserting this spec

- `tests/debug_locals.rs`
- `tests/workaround_consumer_models.rs` — the original `Blizzard_ScriptErrors` handler.

## Known gaps (current cycle)

- [ ] The client can mark the whole result as secret; the condition is UNKNOWN. Here the result is an ordinary string. The stock handler calls `string.gsub` on it, and rilua's `gsub` rejects a secret string.
- [ ] `<forbidden table>` has no test.
- [ ] A state flag of the client selects a second code path that was not traced (UNKNOWN).

## Out of scope

- Coroutine arguments; the client function has none.
