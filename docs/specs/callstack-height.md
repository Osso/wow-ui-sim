# Callstack height

VERIFIED (W7, Retail 70688 and Forever 70707): `GetCallstackHeight` counts Lua frames and excludes the current native call. Global `GetSourceLocation()` reports `short_src:line` at stack level two.

## What it must do

- [x] Report a greater value inside a nested Lua call than at the shallower call site.
- [ ] **INFERRED (Retail and Forever):** Store a supplied error frame height until the caller clears it with `nil`. Return `nil` when no override is set. The original `Blizzard_ScriptErrors` handler must report locals from the selected frame, not from a fixed depth or the other active frame.
- [ ] **VERIFIED (pinned declarations and consumers):** `FrameScriptDocumentation.lua:189–195,480–487` declares a nilable height. `Blizzard_SharedXMLBase/ErrorUtil.lua:1–5,17–25` sets and clears the height. `Blizzard_ScriptErrors/Blizzard_ScriptErrors.lua:48–63` uses it to select the frame to report.

## How it works

- [Lua API system](../wiki/systems/lua-api.md)

## Implementation inventory

- `src/lua_api/globals/real/debug_environment.rs` — Retail and Forever call-frame query.
- `src/lua_api/workarounds/temporary/debug_environment_defaults.rs` — legacy-profile fallback.

## Tests asserting this spec

- `tests/callstack_height.rs`
- `tests/wowless_debug_math.rs` — source location and protected calls.
- `tests/workaround_consumer_models.rs` — original `Blizzard_ScriptErrors` consumer with two selected frames.

## Known gaps (current cycle)

- [ ] INFERRED: `GetSourceLocation()` returns no values when the requested frame has no Lua source location (`FrameScriptDocumentation.lua` specifies `MayReturnNothing`). UNKNOWN: exact stack tail formatting and native handler wrapper depth.

## Out of scope

- Automatic capture by the native runtime error dispatcher, coroutine isolation, and error text formatting are UNKNOWN or outside the explicit-height model.
