# Frame event removal

`Frame:UnregisterEvent(name)` validates the event name, then removes an existing listener from the frame. See the [event system](../event-system.md) for dispatch architecture.

## What it must do

- [x] **CLEANROOM-VERIFIED (item 19, Retail 70688 `0x14086f650` / Forever 70707 `0x140867280`):** On the immediate path, a recognized event with no listener is a no-op and returns one `false`. An unrecognized name raises `Attempt to unregister unknown event "%s"`.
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
- `tests/wowless_sync.rs` — immediate absent, registered and unknown removal.

## Out of scope

Deferred-list parity, native Classic name gates, callback registration, and vendor changes.
