# Frame event removal

`Frame:UnregisterEvent(name)` validates the event name, then removes an existing listener from the frame. See the [event system](../event-system.md) for dispatch architecture.

## What it must do

- [x] **VERIFIED (item 19, clean-room 405; Retail, PTR, Forever, Mists):** A known event with no listener returns one `false`. A name that is neither a frame event nor a callback event raises `X:UnregisterEvent(): X:UnregisterEvent(): Attempt to unregister unknown event "E"`. `X` is the frame name, or the object type without a name. `E` is the caller's string. The message has at most 199 bytes and no taint line.
- [x] **INFERRED:** The unknown-event text of `RegisterEvent` has the same label and limit.
- [x] **VERIFIED (405):** Order: remove all callbacks of this frame for the event (unit callbacks INFERRED outside Retail); test for a frame event; check the caller; remove the registration. The result is `true` only if the call removed a callback or a registration. Callbacks of other frames stay. INFERRED: global callbacks stay.
- [x] **VERIFIED (405; Retail, PTR, Forever):** For a restricted frame event, a tainted caller is refused, also with nothing registered: `ADDON_ACTION_FORBIDDEN` (PTR INFERRED), no Lua error, the registration stays. The callbacks are already removed, and then the result is `true`. Callback-only events do not reach this check. Mists has no restriction and no forbidden-aspect check here; the other Classic clients follow Mists (INFERRED).
- [x] **VERIFIED (405):** A wrong argument raises `Usage: local registered = self:UnregisterEvent(eventName)`. Era and Anniversary INFERRED. Wrath keeps `false`.
- [ ] Mists, Era and Anniversary have no list of known events in the simulator: each nonempty name is accepted, and no unknown-event error occurs.
- [x] **VERIFIED (406; Retail, PTR, Forever, Mists):** `UnregisterAllEvents` removes the [callbacks of the frame](frame-event-callbacks.md) first, then its registrations and its all-events entry. INFERRED: global callbacks stay.
- [x] Removing a registered `PLAYER_LOGIN` returns one `true`, clears registration, and stops delivery. Repeated removal returns one `false`. Rejection of an unknown name preserves other listeners and delivery.
- [x] Keep Retail/PTR registration strict for unrecognized events. `PLAYER_EQUIPED_SPELLS_CHANGED`, including the cached `Base.lua:697` cleanup call, is a recognized event.
- [ ] **CLEANROOM-VERIFIED:** A native deferred-list enqueue can return `true`. **UNKNOWN:** Exact triggers, ordering, and callback-time behavior beyond the observed branch. The simulator immediate path does not model that deferred list.

## How it works

- [Event system](../event-system.md)
- [Frame unit-event filtering](frame-unit-event-filter.md)
- [Forbidden event-input policy](forbidden-aspect-event-input.md)

## Implementation inventory

- `src/lua_api/frame/methods/text_attribute_event/events.rs` — validates the name and the frame's restrictions before changing listeners.
- `src/lua_api/globals/admin_events.rs` — existing synchronous simulator dispatch used by the fixture.

## Tests asserting this spec

- `tests/frame_unregister_unknown.rs` and `tests/fixtures/frame_unregister_unknown.lua` — immediate false return, unknown-name rejection, and known-event registration, dispatch and removal.
- `tests/restricted_event_registration.rs` — tainted callers, restricted and callback-only events.
- `tests/wowless_sync.rs` — immediate absent, registered and unknown removal.

## Out of scope

Deferred-list parity and vendor changes. Callback registration has [its own contract](frame-event-callbacks.md).
