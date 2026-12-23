# Protected global calls

The simulator applies a best-guess protection policy to registered globals and C namespace functions. The policy is implemented in `src/lua_api/globals/real/protected_globals.rs`.

## Best-guess basis

Native evidence establishes the diagnostic events and that a refused call returns without raising. It does not establish the protected function set. The membership list uses the Warcraft Wiki `World_of_Warcraft_API` API tags captured on 2026-10-31. Protection membership and combat policy remain best guesses, not native-verified facts. For Logout and Quit, native return behavior is UNKNOWN; the common policy takes precedence over the older session-specific error expectation, so refusal emits the event and returns normally.

## What it must do

- [x] An insecure `TargetUnit` call returns no values, leaves the target unchanged, and emits `ADDON_ACTION_FORBIDDEN` with the addon origin and `TargetUnit()`.
- [x] The Blizzard `GameEvent` consumer shows `ADDON_ACTION_FORBIDDEN` for that event.
- [x] A secure `TargetUnit` call executes normally.
- [x] Insecure `Logout` and `Quit` emit `ADDON_ACTION_FORBIDDEN`, return normally and leave session state unchanged; secure calls retain their transitions.
- [x] Insecure direct and callback-mediated `securecall` invocations cannot launder protected calls.
- [x] Insecure `SetBinding` executes outside combat, but in combat returns no values, leaves the binding unchanged, and emits `ADDON_ACTION_BLOCKED` with origin and `SetBinding()`.
- [x] Classic (clean room request 105, VERIFIED on Mists, INFERRED on Wrath, Era and Anniversary): a tainted `C_Macro.RunMacroText` call emits `ADDON_ACTION_FORBIDDEN` in and out of combat, before the argument checks, and returns nothing. The Wrath global `RunMacroText` does the same (INFERRED).
- [x] Classic, same evidence: a tainted `RunMacro` call for a macro that does not exist returns without an event. For a macro that exists it emits `ADDON_ACTION_FORBIDDEN`.
- [x] Wrath: the global `UseItemByName` has the policy of `C_Item.UseItemByName` (INFERRED).
- [ ] Apply the same policy to the other registered names in the community list, without publishing missing functions.

## How it works

- See [Lua API](../wiki/systems/lua-api.md).

## Implementation inventory

- `src/lua_api/globals/real/protected_globals.rs`: policy names and call protection.
- `src/lua_api/env_init/mod.rs`: installs the policy during environment initialization.
- `src/lua_api/globals/real/mod.rs`: registers the module.

## Tests asserting this spec

- `tests/spell_macro_verbs.rs`: the macro calls on Classic.
- `tests/wrath_macro_commands.rs`: `UseItemByName` on Wrath.
- `tests/protected_globals.rs`: loader-tainted addon, original Blizzard popup consumer, secure calls and combat binding behavior on Retail and PTR.

## Known gaps (current cycle)

- [ ] A refused call from a running macro emits `ADDON_ACTION_FORBIDDEN`, not `MACRO_ACTION_FORBIDDEN` (VERIFIED on Mists for the macro source). The taint model has no macro source.
- [ ] Retail, PTR and Forever do not refuse a tainted `C_Macro.RunMacroText`; request 105 did not read those clients.
- [ ] Exact native protection membership and event payload text remain unknown.
- [ ] Protection lists can differ between client builds and profiles; the community list is not native proof for each build.
- [ ] Test the remaining registered names and profile-specific exposure.

## Out of scope

- Hardware-event restrictions: the simulator has no hardware-event model for this policy.
