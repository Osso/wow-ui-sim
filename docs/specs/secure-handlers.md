# Secure handlers

The `SecureHandler*` globals and the restricted snippet API belong to the client's `SecureHandlers.lua`,
`RestrictedExecution.lua` and `RestrictedFrames.lua`. The simulator does not
define it.

## What it must do

- [ ] Publish `SecureHandlerExecute`, `SecureHandlerWrapScript`,
      `SecureHandlerUnwrapScript` and `SecureHandlerSetFrameRef` only through the
      loaded vendor file. An environment without the Blizzard UI has none.
- [ ] There is no `SecureHandlerGetFrameRef`: no client defines it.
- [ ] Real frames have no `ChildUpdate` method. Snippets call it on a restricted
      handle, or on `control` on Wrath.

## How it works

`Blizzard_RestrictedAddOnEnvironment`, or FrameXML on Wrath, runs the snippets.
The simulator supplies the frame methods, scripts and attribute events that the
vendor files use.

## Implementation inventory

- `src/lua_api/frame/methods/` -- frame methods behind the vendor handles.

## Tests asserting this spec

- `tests/secure_handler_api.rs`
- `tests/security_api.rs` -- frame refs, execution, unwrap.
- `tests/security_state_drivers.rs` -- `ChildUpdate` from a snippet.
- `tests/blizzard_restricted_addon_environment_loads.rs` -- vendor publication.

## Known gaps (current cycle)

- [ ] No run yet.

## Out of scope

State drivers: see [state drivers](state-drivers.md).
