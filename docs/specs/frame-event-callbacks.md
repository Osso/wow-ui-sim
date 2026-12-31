# Frame event callbacks

`Frame:RegisterEventCallback(event, func)` and `Frame:RegisterUnitEventCallback(event, func, unit)` give a frame a function for an event. They are not event registrations. See the [event system](../event-system.md) and [global callbacks](global-event-callbacks.md).

Evidence: clean-room answer 406, VERIFIED on Retail, PTR, Forever and Mists unless noted. Era and Anniversary follow Mists (INFERRED). Wrath has no such native methods.

## What it must do

- [x] Only a fixed set of events has callbacks: `COMBAT_LOG_APPLY_FILTER_SETTINGS`, `COMBAT_LOG_EVENT`, `COMBAT_LOG_EVENT_UNFILTERED`, `COMBAT_LOG_REFILTER_ENTRIES`, `ENCOUNTER_STATE_CHANGED`, `MINIMAP_PING`, `TOOLTIP_SHOW_ITEM_COMPARISON`, and on Retail, PTR and Forever the four `CLASS_TALENTS_SWITCH_TO_*` names. The unit form knows only `MINIMAP_PING`. Every other name raises `Attempt to register unknown event "<name>"`.
- [x] A callback is no listener: `OnEvent` does not run for it, and `IsEventRegistered` does not report it.
- [x] `IsEventRegistered` reads only the plain and unit registrations of the frame. It is `false` for an unknown name and, VERIFIED on Retail, after `RegisterAllEvents` only. A wrong argument raises `Usage: local isRegistered, (units)* = self:IsEventRegistered(eventName)`. Wrath keeps `false`.
- [x] Order of one event: the frames registered for it, then the `RegisterAllEvents` frames, then all callbacks.
- [x] Callback-only events never reach `RegisterAllEvents` frames. INFERRED: `COMBAT_LOG_EVENT` and `COMBAT_LOG_EVENT_UNFILTERED` do not either.
- [x] `UnregisterEvent` and `UnregisterAllEvents` [remove the callbacks of the frame](frame-event-removal.md).
- [ ] Each frame has its own list for an event. The rules of the lists, the changes during a pass and the errors are those of the [global callbacks](global-event-callbacks.md), which run first (VERIFIED, answer 411). A second registration does not replace the first.
- [ ] The function can be a function container (from wowless). The result is `true`.
- [ ] Callbacks without a unit run before unit callbacks (VERIFIED for `MINIMAP_PING`, answer 411).
- [ ] Simulator policy: frames keep the order of their first registration. The client order is that of a hash table and is not specified (VERIFIED, 411).
- [x] VERIFIED (answer 413; Retail, PTR, Forever, Mists): `C_EventUtils.IsEventValid(name)` ignores the letter case and knows the frame events only. A callback-only name gives false; `COMBAT_LOG_EVENT`, `COMBAT_LOG_EVENT_UNFILTERED` and `ENCOUNTER_STATE_CHANGED` give true. A call without a name raises the usage text.

## Implementation inventory

- `src/event/valid_events.rs` — the sets of names and the events that reach `RegisterAllEvents` frames.
- `src/lua_api/event_callback_lists.rs` — storage and dispatch, shared with the global functions.
- `src/lua_api/env_events.rs`, `src/lua_api/globals/state_backed_queries.rs` — the two senders.

## Tests asserting this spec

- `tests/frame_event_callbacks.rs` — all points above.
- `tests/event_callback_lists.rs` — list rules.
- `tests/admin_event_api.rs` — unit filters, and global callbacks before frame callbacks.
