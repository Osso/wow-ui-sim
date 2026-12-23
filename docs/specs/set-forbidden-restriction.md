# SetForbidden restriction

`FrameScriptObject:SetForbidden` marks a script object forbidden. On every client a tainted (addon) call has no effect and is reported. The evidence for each client is below. Implementation notes are in [Retail core behavior probes](../wiki/investigations/retail-core-behavior-probes.md).

## What it must do

- [x] On Retail, a tainted `SetForbidden(true)` and `SetForbidden(false)` on an addon-created normal frame return without error and leave `IsForbidden()` false. Native source: live Retail `12.0.5.67823` probe (`CoreBehaviorProbe.ForbiddenState`); declaration `SimpleFrameScriptObjectAPIDocumentation.lua:288-292` carries `HasRestrictions = true`.
- [x] On PTR, the same tainted calls are a no-op. The PTR `12.1.7.70493` copy of `SimpleFrameScriptObjectAPIDocumentation.lua` is byte-identical to the Retail copy (sha256 `09c85f7ee160d6f4d39765ba92a93ccd112d9e578b48d6f99b79f65e2ec42b1d`) and declares `SetForbidden` with `HasRestrictions = true` at `:288-292`; the pinned PTR secure environment guards its own call with `issecure()` (`Blizzard_RestrictedAddOnEnvironment/RestrictedExecution.lua:397-400`). No native PTR probe exists, so the PTR case is INFERRED from that identical declaration and consumer. `tests/protected_frame_enforcement.rs` asserts the observable result on both profiles.
- [x] On WowForever, the same tainted calls are a no-op. The WowForever `1.60.1.70707` copy of `SimpleFrameScriptObjectAPIDocumentation.lua` is byte-identical to the Retail copy (same sha256; profile provenance `~/.cache/wow-ui-sim/blizzard-ui/wowforever/AddOns/.wow-ui-sim-blizzard-ui-provenance` records `product=wowf`, `version=1.60.1.70707`) and declares `SetForbidden` with `HasRestrictions = true` at `:287-295`; its `Blizzard_RestrictedAddOnEnvironment/RestrictedExecution.lua:397-400` also reaches the call only under `issecure()`. No native WowForever probe covers `SetForbidden` (`handoff/native-evidence-70707` has no match), so the wowforever case is INFERRED from those bytes, like PTR.
- [ ] On Mists the same tainted calls have no effect. VERIFIED (clean-room request 100). On Wrath, Era and Anniversary: INFERRED from Mists. The Mists, Era and Anniversary documentation declares `SetForbidden` without `HasRestrictions` (same file `:116-121`), so the missing key does not mean that the call is free.
- [ ] A refused call sends one event with the addon name and `SetForbidden()`: `ADDON_ACTION_FORBIDDEN` on Retail, PTR and Forever, `ADDON_ACTION_BLOCKED` on Mists, Wrath, Era and Anniversary. VERIFIED on Retail and Mists, INFERRED on the others.
- [ ] `IsForbidden` has no taint test: a tainted caller reads the real state.
- [x] Secure code keeps the effect: `SetForbidden(true)` marks the frame and `IsForbidden()` reports true (`tests/protected_frame_enforcement.rs::test_secure_set_forbidden_marks_frame_forbidden`).
- [x] The no-op never changes state: a following `SetForbidden(false)` from tainted code also leaves the frame un-forbidden.

### `CreateForbiddenFrame` (Mists, Era, Anniversary)

- [ ] The simulator publishes the function on these three clients. INFERRED: the native clients have it while the vendor UI loads. VERIFIED: their vendor files call it (`Blizzard_SharedXMLBase/Pools.lua:548,672`) and `Blizzard_EnvironmentCleanup/Classic/EnvironmentCleanup.lua:4` removes it from the public environment. So an addon that loads after that file finds nil.
- [ ] It takes the arguments of `CreateFrame` and returns a frame that is already forbidden, also for a tainted caller. It sends no `ADDON_ACTION_BLOCKED`: the creator sets the flag and does not call `SetForbidden`. INFERRED from the function name and its vendor callers.
- [ ] The flag is set before the templates, as the `forbidden` option of [`CreateFrameWithOptions`](create-frame-with-options.md) does, so the children from templates are forbidden too. INFERRED.
- UNKNOWN: what the native Classic function does for a tainted caller. It can refuse the call, as `CreateFrameWithOptions` does with `forbidden` on Retail (VERIFIED there).

## How it works

- [Retail core behavior probes](../wiki/investigations/retail-core-behavior-probes.md)
- [Protected frame enforcement](../protected-frame-enforcement.md)

## Implementation inventory

- `src/lua_api/frame/methods/text_attribute_event/attributes.rs` — `set_forbidden`; the gate is active on all clients.
- `src/lua_api/globals/real/protected_globals.rs` — `refuse_tainted_set_forbidden`: the gate and the event of each client.
- `src/lua_api/frame/methods/text_attribute_event/mod.rs` — unconditional `SetForbidden`/`IsForbidden` registration.
- `src/lua_api/globals/create_frame/mod.rs` — `create_forbidden_frame`, compiled for `classic_client_api`.

## Tests asserting this spec

- `tests/protected_frame_enforcement.rs` (all clients) — `test_tainted_set_forbidden_has_no_effect_and_reports_the_caller`, `test_tainted_caller_reads_and_cannot_clear_forbidden_state`, `test_secure_set_forbidden_marks_frame_forbidden`.
- `tests/create_forbidden_frame.rs` — a tainted caller and the arguments, on Mists, Era and Anniversary.

## Known gaps (current cycle)

- [ ] No native test covers the refused call on PTR, Forever, Wrath, Era and Anniversary.

## Out of scope

Forbidden-state propagation to referenced frames, access-restriction masks, and any combat-lockdown interaction. Those have separate contracts.
