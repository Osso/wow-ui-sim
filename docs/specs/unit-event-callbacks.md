# Unit event callbacks

`RegisterUnitEventCallback` and `UnregisterUnitEventCallback` provide ordinary unit-filtered global callback lifecycle from retail 12.0.0. Source: `src/lua_api/globals/real/event_callbacks.rs`. See [global callbacks](global-event-callbacks.md) and [event architecture](../event-system.md).

## What it must do

- [x] Retail and Forever: register and unregister return a boolean, not a handle. PTR retains zero results for both unit operations.
- [x] VERIFIED unknown-event texts: `RegisterUnitEventCallback Attempt to register unknown event "%s"` / `UnregisterUnitEventCallback Attempt to unregister unknown event "%s"` (cleanroom-answer-9).
- [x] Invoke registered functions or modeled FunctionContainers with `nil, ...payload` when the first event argument matches the registered unit token.
- [x] Deliver through both environment firing and synchronous Lua/model dispatch.
- [x] Preserve other callback identities and other unit registrations when removing one registration.
- [x] Isolate registrations between environments.
- [x] Support the actual pinned `Event.RegisterUnitCallback` wrapper and its `Unregister` handle.

Exact unit-string matching, nonempty-unit validation, idempotent duplicates, snapshot dispatch, insertion order and global-before-unit-before-frame ordering are simulator policies, not verified native semantics. Existing callback error policy remains unchanged. Native token aliases, lists, validation and security are not established by these tests.

W26 eligibility (VERIFIED cleanroom-answer-10, superseding answer-9): the unit form accepts only `MINIMAP_PING` (hash `0xda56c3dedd2f3727`, also its extra plain-set gate; pinned payload first argument `unitTarget` is a unit token, then `y`, `x`). The other 10 plain-set events and `UNIT_HEALTH` raise the unit unknown-event errors (`RegisterUnitEventCallback Attempt to register unknown event "%s"` / `UnregisterUnitEventCallback Attempt to unregister unknown event "%s"`; frame method: `Frame:RegisterUnitEventCallback(): Attempt to register unknown event "%s"`). Lowercase `minimap_ping` folds to uppercase and is accepted. Retail and Forever callback restriction reads host restriction state, not taint (cleanroom-answer 2026-12-16): the clean-room gates cover `MINIMAP_PING` (existing restricted-actions state; INFERRED mapping: any active restriction type) and global `COMBAT_LOG_EVENT_UNFILTERED` (`C_RestrictedActions` restriction type 0 active; INFERRED mapping to host combat restriction, including `addonCombatRestrictionsForced`, not `player.in_combat`). With host state inactive the gate allows an unrestricted registration to return one true and deliver. A denial returns exactly one `false` and stores nothing; FireEvent delivers nothing. The runtime values for an ordinary addon outside combat and the forced-setting mapping are UNKNOWN. For other restricted callback events the native gate is UNKNOWN and prior registration/storage rules remain. Restricted registrations filter by exact first-payload token when allowed (simulator policy); duplicate and missing-removal results remain INFERRED (`true` for success, missing removal UNKNOWN). Pinned `Event.RegisterUnitCallback` (`Blizzard_SharedXMLBase/Event.lua`) forwards event/unit unchanged and has no retail/wowforever in-cache consumers.

## How it works

- [Event architecture](../event-system.md)
- [Global callback contract](global-event-callbacks.md)

## Implementation inventory

- `src/lua_api/globals/real/event_callbacks.rs`: unit-keyed registry using shared identity updates and invocation.
- `src/lua_api/globals/register.rs`: historical API publication.
- `src/lua_api/workarounds/temporary/dispatcher_callback_defaults.rs`: earlier-profile compatibility only.

## Tests asserting this spec

`tests/global_event_callbacks.rs`: `unit_event_callback_` tests; all four lifecycle tests pass while host restriction is inactive. Commit `c1d401ba3` reached RED 0/4 on missing initial delivery. Runtime `0a0ac416f` plus publication `0835b3c94` passes 12/12 each on retail 12.0.0/12.0.5/12.0.7: four unit-callback and eight global-callback regressions. Fallback tests pass 2/2 retail and 3/3 Mists. Fmt/check/default builds and startup `[]` pass. Metadata proof `539c44c57`: two credits, 63 renewals, 20 additions, 15,124 fresh / zero stale, validator exit 0 / 3,410 rows; totals **2351 / 1057 / 2**, snapshot **1,083 / 282**. Ledgers: `/tmp/verify-unit-event-callbacks-ledger.json`, `/tmp/verify-unit-event-callback-metadata-ledger.json`.

## Known gaps (current cycle)

Active restriction denial returns one false and stores nothing; ordinary runtime values outside combat are UNKNOWN.

## Out of scope

Native aliases/list matching (pinned docs declare variadic `units` for the method form; global form declares one `unit` — modeled as one token), restricted event eligibility, secrecy/taint and full-LoD behavior. No VM changes.
