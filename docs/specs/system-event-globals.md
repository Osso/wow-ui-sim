# System messages and registered frames

## What it must do

- [x] VERIFIED (W21, Retail 70688 and Forever 70707): `GetFramesRegisteredForEvent(event)` and `SendSystemMessage(message)` accept strings and numbers. Invalid or absent first arguments raise `Usage: GetFramesRegisteredForEvent("event")` and `Usage: SendSystemMessage("message")`, respectively.
- [x] VERIFIED: the specific-event bucket follows the general arrays. INFERRED: enumerate all-event frames first, then explicit registrations as separate return values. A frame in both lists appears twice. Delivery still calls it once.
- [x] VERIFIED: `SendSystemMessage` returns zero results. INFERRED: reuse the [local system chat producer](retail-visible-ui-17.md) synchronously, with the message first. The original `Blizzard_ChatFrameBase/Shared/SlashCommands.lua` calls it at Retail line 1153 and Forever line 1198.

## Tests

`tests/wowless_system_events.rs` covers registration removal and overlap, message delivery, numeric conversion, arity and usage errors.

## Known gaps

- [ ] UNKNOWN: native flag meanings for frame inclusion, which general array contains all-event listeners, unit filter policy, exact message timing and payload. Do not infer a shown-only rule.
- [ ] VERIFIED: native message dispatch checks caller metadata. Its meaning is UNKNOWN; no simulator gate is assumed.
