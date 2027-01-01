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

### `CreateForbiddenFrame`

Source: clean-room request 435 on Retail, PTR, Forever and Mists; the labels are of that answer. ASSUMPTION: Era and Anniversary are as Mists.

- [ ] Every client except Wrath has the function in the public and in the secure environment. VERIFIED. `Blizzard_EnvironmentCleanup` removes the public name, so an addon that loads after it finds nil. VERIFIED in the stock files of the six clients. No stock file of Wrath uses the name.
- [ ] It is the same function as `CreateFrame` with one flag: the same five arguments, and its error texts say `CreateFrame`. VERIFIED.
- [ ] A tainted caller is refused with the text of [the marked templates](forbidden-template-scope.md). No frame is made and no `ADDON_ACTION_*` event is sent. VERIFIED.
- [ ] The tests have this order: argument types, parent, empty type, tainted caller, frame type and template. VERIFIED. So a tainted caller with a wrong argument gets the usage text.
- [ ] A secure caller gets a frame that is forbidden before its templates run, so OnLoad and the template children see the state. VERIFIED.
- [ ] Until the call returns, every new object is forbidden, also one that an OnLoad creates with another parent. INFERRED.
- [ ] The call sets only the creation bit. A later region of the frame is forbidden. A later frame that `CreateFrame` or `SetParent` puts below it is not. After `SetForbidden` on the parent, that frame is forbidden too.
- [ ] The global name of the frame holds the value that the call returns.

These errors of `CreateFrame` come with both names and have the position of the Lua caller. VERIFIED.

- [ ] No first argument, or one that is not a string or a number; a parent that is not nil and not a table: the usage text.
- [ ] A parent table that is not a frame: `Wrong object type for function`.
- [ ] A forbidden parent from tainted code: `Attempt to access forbidden object from code tainted by an AddOn`.

## How it works

- [Retail core behavior probes](../wiki/investigations/retail-core-behavior-probes.md)
- [Protected frame enforcement](../protected-frame-enforcement.md)

## Implementation inventory

- `crates/sim-frames/src/lua_api/frame/methods/text_attribute_event/attributes.rs` — `set_forbidden`; the gate is active on all clients.
- `src/lua_api/globals/real/protected_globals.rs` — `refuse_tainted_set_forbidden`: the gate and the event of each client.
- `src/lua_api/frame/methods/text_attribute_event/mod.rs` — unconditional `SetForbidden`/`IsForbidden` registration.
- `src/lua_api/globals/create_frame/mod.rs` — `create_forbidden_frame`, `parse_create_frame_args` (order of the tests).
- `crates/sim-frames/src/lua_api/globals/create_frame/template_scope.rs` — `with_forbidden_creation`: the state until the call returns.
- `crates/sim-base/src/widget/registry/mod.rs` — `inherit_creation_state`: the one place that gives the state to a new object.

## Tests asserting this spec

- `tests/protected_frame_enforcement.rs` (all clients) — `test_tainted_set_forbidden_has_no_effect_and_reports_the_caller`, `test_tainted_caller_reads_and_cannot_clear_forbidden_state`, `test_secure_set_forbidden_marks_frame_forbidden`.
- `tests/create_forbidden_frame.rs` — all clients except Wrath.

## Known gaps (current cycle)

- UNKNOWN: the text for an empty frame type. The simulator gives the text of an unknown type.
- UNKNOWN: a region on a parent that has only the bit of `SetForbidden`, and whether a `ScopedModifier` that loads during a forbidden creation ends the state. The simulator makes both forbidden.
- UNKNOWN: whether the objects of an add-on that loads during a forbidden creation are forbidden. The simulator makes them forbidden, but does not mark the virtual templates of that add-on.
- [ ] No native test covers the refused call on PTR, Forever, Wrath, Era and Anniversary.

## Out of scope

Forbidden-state propagation to referenced frames, access-restriction masks, and any combat-lockdown interaction. Those have separate contracts.
