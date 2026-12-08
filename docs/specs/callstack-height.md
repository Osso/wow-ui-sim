# Callstack height

`GetCallstackHeight` reports the active rilua call-frame index on Retail and WoW Forever. Its mapping to native call-stack height is **INFERRED R88g9 (native evidence pending)**.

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
- `tests/workaround_consumer_models.rs` — original `Blizzard_ScriptErrors` consumer with two selected frames.

## Known gaps (current cycle)

- [ ] Confirm whether native results count Lua frames, C frames, or another stack boundary (R88g9).

## Out of scope

- Automatic capture by the native runtime error dispatcher, coroutine isolation, and error text formatting are UNKNOWN or outside the explicit-height model.
