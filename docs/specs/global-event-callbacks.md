# Global event callbacks

`RegisterEventCallback` and `UnregisterEventCallback` model ordinary global callback lifecycle from retail 12.0.0, independently of frame listeners. Source: `src/lua_api/globals/real/event_callbacks.rs`. See [event architecture](../event-system.md).

Publication covers every client except Wrath. The fixed name set on Mists is VERIFIED (clean-room 406: no `CLASS_TALENTS` names); the return values and the unit rule there, and everything on Era and Anniversary, are INFERRED. The Classic clients have no restriction state in the simulator, so `MINIMAP_PING` and `COMBAT_LOG_EVENT_UNFILTERED` are never denied there. Wrath keeps four inert defaults. PTR 12.1.7.70493 vendor `Blizzard_ChatFrame/Shared/ClassTalentHelper.lua:15-33` registers its four `CLASS_TALENTS_SWITCH_*` callbacks through this global (file identical to Retail 12.1.5); without publication the talent helpers dispatch into the void.

## What it must do

- [x] Register an ordinary callback for a known callback event and return one boolean.
- [ ] A plain function runs under the source of the code that registered it, a function with its own tag under that tag; then the former source is current again. INFERRED on Retail and Forever, UNKNOWN on the other clients (answer 593). The same holds for callbacks of frames.
- [x] Deliver `nil, ...eventPayload` through both Rust environment event firing and synchronous Lua/model event dispatch on Retail, PTR and Forever, including unit callbacks.
- [ ] VERIFIED (answer 411, static; Retail, PTR, Forever, Mists): each call with a plain Lua function makes a new entry. A function registered twice runs twice, and an unregister call with a plain function matches nothing. Not confirmed on a live client. No stock file unregisters a plain function: `Event.lua:11,25` pass a container on all clients.
- [ ] From wowless (answer 411: UNKNOWN): a function container is in a list once, at its first place. Removal of a container moves the last entry into its place.
- [ ] From wowless: register and unregister return `true`, also when they change nothing. A denied call returns `false`.
- [ ] VERIFIED (411): the global list runs before the [lists of frames](frame-event-callbacks.md), each in registration order. From wowless: a global unregister call leaves the lists of frames alone.
- [ ] VERIFIED (411): while a list runs, its changes wait until the pass ends, in request order; a removed callback still runs in that pass. INFERRED (411): the rule is per list, so a list that did not run yet takes a change at once; a nested event sees the list without the waiting changes and does not apply them.
- [x] Isolate registrations between environments.
- [x] Accept actual `C_FunctionContainers.CreateCallback` objects without invoking callbacks during validation; reject unrelated userdata without probing its methods.
- [x] Load pinned `Blizzard_SharedXMLBase/Event.lua` unchanged and deliver its callback payload through both dispatch paths until `handle:Unregister()`.
- [x] Preserve container identity, cancellation and registry-only GC survival; invoke existing container `Invoke(nil, ...payload)` behavior.
- [x] VERIFIED (Retail 70688 / Forever 70707, W26): the global and frame callback selectors match the eleven entries in `crates/sim-event/src/valid_events.rs::CALLBACK_EVENTS`, with ASCII uppercase folding. The [unit form](unit-event-callbacks.md) accepts only `MINIMAP_PING`.
- [x] VERIFIED: nonmembers raise an unknown-event error. The ordinary unregister error uses “register”; the unit unregister error uses “unregister”. The simulator uses host restriction state, not taint, for `MINIMAP_PING` and `COMBAT_LOG_EVENT_UNFILTERED` (bounded clean-room routes from 2026-12-16): `MINIMAP_PING` reads the existing restricted-actions state (INFERRED: any active restriction type), and `COMBAT_LOG_EVENT_UNFILTERED` reads `C_RestrictedActions` restriction type 0 active (INFERRED mapping: the host combat-restriction state, including `addonCombatRestrictionsForced`, not `player.in_combat`). The default inactive host state allows. A denied call returns one false and stores nothing; an unrestricted registration returns one true and delivers. Other restricted callback events follow the taint rule below. Success returns one true. PTR uses the same model (INFERRED). Ordinary addon runtime restriction values outside combat remain UNKNOWN.
- [x] VERIFIED (clean-room item 59, Retail 70688 / Forever 70707): the check runs before storage. For `COMBAT_LOG_APPLY_FILTER_SETTINGS` and `COMBAT_LOG_REFILTER_ENTRIES` (restricted, no modeled gate) a secure caller gets true and is stored and delivered; a tainted caller gets false and nothing is stored. Secure `Blizzard_CombatLogProcessor.lua:21-23` depends on it. Not modeled yet in the callback forms: the same taint rule for `COMBAT_LOG_EVENT_UNFILTERED` and `MINIMAP_PING` (with `addonChatRestrictionsEnabled`), `ADDON_ACTION_FORBIDDEN`, and the frame and unit callback forms. Script registration has [its own contract](restricted-event-registration.md).

- [x] VERIFIED (W28, Retail 70688 / Forever 70707): the global unknown-event builder appends `\nLua Taint: <name>` or, without a taint name, `\nNo Lua Taint` before raising. INFERRED: `pcall` catches that text, the executing stack supplies the name, and unit unregister uses the same builder. Frame methods use a different raiser and keep their existing text. Empty-name and source-prefix behavior are UNKNOWN.
- [ ] An error in a callback goes to the error handler while the failed function is on the stack, as for [frame callbacks](frame-event-callbacks.md). The other callbacks still run, the failed one stays registered, and the sender of the event gets no error. VERIFIED on Retail, PTR, Forever and Mists (answer 411).

**CLEANROOM-VERIFIED (item 20):** Ordinary `Frame:RegisterEvent` admits `ENCOUNTER_STATE_CHANGED` on a fresh frame (`0x140852d20` / `0x14084b630`). The global and frame callback selectors share classification and reject `UNIT_PING_PIN_ADDED`, `UNIT_PING_PIN_REMOVED`, and `TUTORIAL_COMBAT_EVENT` as unknown (`0x140853bb0` / `0x14084c430`). The global format starts with `RegisterEventCallback Attempt to register unknown event` (no colon); the frame format has the frame and method prefix. A policy denial returns one `false`. The aspect denial is governed by the [forbidden event-input contract](forbidden-aspect-event-input.md). **WOWLESS-ONLY / UNKNOWN:** The conditional policy includes `COMBAT_LOG_EVENT`, `COMBAT_LOG_EVENT_UNFILTERED`, and the three named ping/tutorial events. The last three still fail the callback classifier. Three other keys and the exact UI-state scopes are unknown.

The global C callback registration above is not `EventRegistry:RegisterCallback`. The latter derives from the pinned Blizzard `CallbackRegistryMixin`; the shipped Lua replaces the existing callback for an `(event, owner)` pair. **WOWLESS-ONLY / UNKNOWN (item 18):** Do not infer a native duplicate rule for other callback stores, or from the simulator's partial-load defaults.

VERIFIED (406): all callbacks run after all frame listeners. The `*Global` names in Wowless `generated.lua` are test labels. The actual calls are to the ordinary globals, as in `Blizzard_SharedXMLBase/Event.lua`.

## How it works

- [Event architecture](../event-system.md)

## Implementation inventory

- `src/lua_api/event_callback_lists.rs`: the lists of global and frame callbacks, their changes and dispatch.
- `src/lua_api/globals/real/event_callbacks.rs`: the global functions, their arguments and restrictions.
- `src/lua_api/globals/register.rs`: historical profile publication.
- `src/lua_api/workarounds/temporary/proxy_object_factories.rs`: internal registry bridge to existing weak backing map and `Invoke`; no new native API.
- `src/lua_api/env_events.rs`: environment event dispatch integration.
- `src/lua_api/globals/state_backed_queries.rs`: synchronous event dispatch integration.

## Tests asserting this spec

`tests/event_callback_lists.rs`: lists, order, changes during a pass and errors, on all clients except Wrath. `tests/global_event_callbacks.rs`: ordinary lifecycle through both dispatch boundaries, arity and environment isolation on Retail, PTR and Forever. Tests `2d43011c2` reached RED 0/4. Container regressions `55cec0a97` load actual cached `Event.lua`: targeted RED 5/8; correction `2ff787d41` passes 8/8 focused tests. Independent proof `/tmp/verify-global-event-callbacks-corrected-ledger.json` passes 8/8 on retail 12.0.0/12.0.5/12.0.7 (12.0.0 exact-byte reuse), plus fmt/check/default binary build and startup `[]`; the original two startup errors are gone. Metadata proof `/tmp/verify-global-event-callback-metadata-ledger.json` at `cf15e178e` records two credits, 118 renewals, 28 additions, 15,098 fresh hashes, zero stale hashes, six bindings, validator exit 0 and 3,410 matching rows. Totals **2348 / 1060 / 2**; snapshot **1,086 / 282**.

## Known gaps (current cycle)

- [ ] Identify the native error builder per other C API before changing any of its error text.
- [ ] Ordinary addon host-restriction runtime values outside combat, the forced-setting-to-type-0 native mapping, and the remaining restricted callback events are UNKNOWN.
- [ ] VERIFIED (411), not modeled: the client runs the lists of `MINIMAP_PING` once for each unit token of the pinging unit, so a callback without a unit can run more than once, and none runs without a token. The simulator runs them once, for the unit of the payload.

## Out of scope

Secret/taint enforcement, and full-LoD behavior remain unverified. The 11 names and the unit-form `MINIMAP_PING` gate are VERIFIED (answer-10); the restricted predicate's runtime value is UNKNOWN. No changes to frame listener storage or VM semantics.
