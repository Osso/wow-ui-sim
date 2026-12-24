# Secure handlers

The restricted snippet API belongs to the client's `SecureHandlers.lua`,
`RestrictedExecution.lua` and `RestrictedFrames.lua`. The simulator does not
define it.

## What it must do

- [ ] Real frames have no `ChildUpdate` method. Snippets call it on a restricted
      handle, or on `control` on Wrath.

## How it works

`Blizzard_RestrictedAddOnEnvironment`, or FrameXML on Wrath, runs the snippets.
The simulator supplies the frame methods, scripts and attribute events that the
vendor files use.

## Implementation inventory

- `src/lua_api/frame/methods/` -- frame methods behind the vendor handles.

## Tests asserting this spec

- `tests/security_state_drivers.rs` -- `ChildUpdate` from a snippet.

## Known gaps (current cycle)

- [ ] No run yet.

## Out of scope

State drivers: see [state drivers](state-drivers.md).
