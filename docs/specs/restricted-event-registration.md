# Restricted event registration through frame scripts

What `Frame:RegisterEvent` and `Frame:RegisterUnitEvent` do with restricted events on Retail, PTR and Forever. The [callback forms](global-event-callbacks.md) are a different path. Source: clean-room item 59 (d). Retail and Forever are VERIFIED; PTR is INFERRED. The Classic events.yaml files restrict no event; Classic results stay as before.

## What it must do

- [x] For a restricted event that `RegisterEvent` knows (`COMBAT_LOG_EVENT`, `COMBAT_LOG_EVENT_UNFILTERED`, `UNIT_PING_PIN_ADDED`, `UNIT_PING_PIN_REMOVED`, `TUTORIAL_COMBAT_EVENT`): a secure caller gets true for a new listener and false for the same listener.
- [x] A tainted caller gets false, nothing is stored, no Lua error is raised and `ADDON_ACTION_FORBIDDEN` is sent.
- [x] `RegisterEvent` with `COMBAT_LOG_APPLY_FILTER_SETTINGS`, `COMBAT_LOG_REFILTER_ENTRIES` or `MINIMAP_PING` raises the unknown-event error for every caller.
- [ ] On Forever `RegisterEvent` with `COMBAT_LOG_EVENT_INTERNAL_UNFILTERED` raises the unknown-event error for every caller; this is not a taint refusal. VERIFIED: the event is not in the client's event tree; the result at run time is INFERRED (request 85).
- [x] `RegisterUnitEvent` with a usable unit raises the unknown-event error for the two combat-log events and these three, for every caller, and sends nothing. Without a usable unit it does the same as `RegisterEvent`.
- [ ] UNKNOWN: the client's condition for the ping and tutorial events other than the caller check, and what `RegisterAllEvents` does with restricted events.

## Implementation inventory

- `src/lua_api/frame/methods/text_attribute_event/events.rs`: caller check before storage.
- `src/event/valid_events.rs`: PTR does not take the script-hidden restricted events from its documented-event list.

## Tests asserting this spec

`tests/restricted_event_registration.rs`, `tests/patch_12_0_0_prose.rs::prose_combat_log_registration_errors_without_delivery`, `tests/wowless_generated_events.rs`, `tests/p1200_mixed.rs::p1200_mixed_event_publication`.
