# Global event callbacks

`RegisterEventCallback` and `UnregisterEventCallback` model ordinary global callback lifecycle from retail 12.0.0, independently of frame listeners. Source: `src/lua_api/globals/real/event_callbacks.rs`. See [event architecture](../event-system.md).

Publication covers Retail, PTR, and WowForever. PTR 12.1.7.70493 vendor `Blizzard_ChatFrame/Shared/ClassTalentHelper.lua:15-33` registers its four `CLASS_TALENTS_SWITCH_*` callbacks through this global (file identical to Retail 12.1.5); without publication the talent helpers dispatch into the void. The inert legacy defaults therefore exclude PTR as well as Retail/WowForever.

## What it must do

- [x] Register an ordinary callback for a known callback event and return one boolean.
- [x] Deliver `nil, ...eventPayload` through both environment event firing and synchronous Lua/model event dispatch.
- [x] Remove the same function identity with zero return values; removing another identity preserves the registration.
- [x] Isolate registrations between environments.
- [x] Accept actual `C_FunctionContainers.CreateCallback` objects without invoking callbacks during validation; reject unrelated userdata without probing its methods.
- [x] Load pinned `Blizzard_SharedXMLBase/Event.lua` unchanged and deliver its callback payload through both dispatch paths until `handle:Unregister()`.
- [x] Preserve container identity, cancellation and registry-only GC survival; invoke existing container `Invoke(nil, ...payload)` behavior.
- [ ] Preserve existing frame listeners and unit-callback APIs.
- [x] W26 eligibility (cleanroom-answer-10, VERIFIED): plain form accepts only the 11 callback-event names `CLASS_TALENTS_SWITCH_TO_LOADOUT_BY_INDEX`, `CLASS_TALENTS_SWITCH_TO_LOADOUT_BY_NAME`, `CLASS_TALENTS_SWITCH_TO_SPECIALIZATION_BY_INDEX`, `CLASS_TALENTS_SWITCH_TO_SPECIALIZATION_BY_NAME`, `COMBAT_LOG_APPLY_FILTER_SETTINGS`, `COMBAT_LOG_EVENT`, `COMBAT_LOG_EVENT_UNFILTERED`, `COMBAT_LOG_REFILTER_ENTRIES`, `ENCOUNTER_STATE_CHANGED`, `MINIMAP_PING`, `TOOLTIP_SHOW_ITEM_COMPARISON` (the simulator's `is_callback_event` catalog); non-members raise the unknown-event error. Unit form accepts only `MINIMAP_PING`. Lowercase members fold to uppercase before the gate. Restricted members (existing `is_restricted_event` predicate) return one `false` on register and unregister while still storing the registration, as frame callbacks do; all other register/unregister results are one boolean (success `true`, duplicate/missing `false` INFERRED). `UNIT_HEALTH` is rejected by both forms (VERIFIED). PTR/Free-standing profiles keep prior behavior (legacy inert defaults off Retail/PTR/Forever).

Insertion order, idempotent storage on duplicate, snapshot dispatch, global-before-frame ordering, and stopping dispatch on callback error are explicit simulator policies, not verified native behavior. Duplicate registration now returns `false` (INFERRED, 1 result); first registration returns `true` (VERIFIED). Unregister returns `true`/`false` for removed/missing (INFERRED). Errors propagate with event context. Native consumers in pinned `Blizzard_SharedXMLBase/Event.lua` establish the nil-owner callback convention.

VERIFIED (cleanroom-answer-9 W26 as refined by cleanroom-answer-10, Retail 70688 / Forever 70707): the four globals are native C functions; `*Global` names are absent natively and undefined in pinned retail/wowforever caches (rg `CallbackGlobal` = 0) — do not add them (Wowless `generated.lua` `*Global` labels call the ordinary globals). Unknown-event texts: `RegisterEventCallback Attempt to register unknown event "%s"`, unit variant likewise, `UnregisterEventCallback Attempt to register unknown event "%s"`, `UnregisterUnitEventCallback Attempt to unregister unknown event "%s"`; unregister arg1 must be string or number. Frame-method forms use `Frame:RegisterEventCallback(): Attempt to register unknown event "%s"` and `Frame:RegisterUnitEventCallback(): Attempt to register unknown event "%s"`. Returns: no handle, at most one boolean; pinned docs declare one `registered` bool for Register, no returns for Unregister; error paths return 0 results. Result codes VERIFIED: 2 unknown/ineligible (raises), 3 restricted (exactly one false), 0 success (exactly one true). Unregister result for restricted members is one `false` even when a registration was removed (under the W26 ruling); for unrestricted members it is one boolean — true when removed, false when missing (INFERRED, main W25 ruling; cleanroom UNKNOWN). Eligibility (answer-10, VERIFIED): plain form is the fixed 11-name set listed above, the same gate as the frame method form; unit form accepts only `MINIMAP_PING` (hash `0xda56c3dedd2f3727`) and rejects the other 10 plus every non-member, including `UNIT_HEALTH` (VERIFIED code 2 in both forms). Lowercase members are supported via uppercase folding (`minimap_ping` registers). Registerable non-callback plain events (e.g. `UNIT_SPELLCAST_SUCCEEDED`, `PLAYER_ENTERING_WORLD`, `UNIT_HEALTH`) raise the unknown-event error. Pinned consumer check: retail/wowforever `Event.lua` `RegisterUnitCallback` has no in-cache consumers; `Event.RegisterCallback` consumers use only restricted set members (`COMBAT_LOG_EVENT`, `COMBAT_LOG_REFILTER_ENTRIES`, `COMBAT_LOG_APPLY_FILTER_SETTINGS`), which store and deliver despite returning `false`; direct global consumers (`ClassTalentHelper.lua`, `TooltipComparisonManager.lua`) use unrestricted members.

## How it works

- [Event architecture](../event-system.md)

## Implementation inventory

- `src/lua_api/globals/real/event_callbacks.rs`: environment-local registry, identity removal, rooted dispatch snapshot.
- `src/lua_api/globals/register.rs`: historical profile publication.
- `src/lua_api/workarounds/temporary/proxy_object_factories.rs`: internal registry bridge to existing weak backing map and `Invoke`; no new native API.
- `src/lua_api/env_events.rs`: environment event dispatch integration.
- `src/lua_api/globals/state_backed_queries.rs`: synchronous event dispatch integration.

## Tests asserting this spec

`tests/global_event_callbacks.rs`: ordinary lifecycle through both dispatch boundaries, arity and environment isolation. Tests `2d43011c2` reached RED 0/4. W25 RED-on-base by construction (no builds in-lane): unknown-event/bad-arg test (base accepted any nonempty string), duplicate-returns-false test (base always true), unit-register arity 0→1. Container regressions `55cec0a97` load actual cached `Event.lua`: targeted RED 5/8; correction `2ff787d41` passes 8/8 focused tests. Independent proof `/tmp/verify-global-event-callbacks-corrected-ledger.json` passes 8/8 on retail 12.0.0/12.0.5/12.0.7 (12.0.0 exact-byte reuse), plus fmt/check/default binary build and startup `[]`; the original two startup errors are gone. Metadata proof `/tmp/verify-global-event-callback-metadata-ledger.json` at `cf15e178e` records two credits, 118 renewals, 28 additions, 15,098 fresh hashes, zero stale hashes, six bindings, validator exit 0 and 3,410 matching rows. Totals **2348 / 1060 / 2**; snapshot **1,086 / 282**.

## Known gaps (current cycle)

- [ ] Callback-time mutation, recursion and error recovery remain untested.

## Out of scope

Native order, secret/taint enforcement, and full-LoD behavior remain unverified. The 11 names and the unit-form `MINIMAP_PING` gate are VERIFIED (answer-10); the restricted predicate's runtime value is UNKNOWN. No changes to frame listener storage or VM semantics.
