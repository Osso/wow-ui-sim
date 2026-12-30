# Totem slot expiry

Retail `SpellBookDocumentation.lua:805–814` and Forever `:870–879` declare `PLAYER_TOTEM_UPDATE(totemSlot)`. The original `Blizzard_UnitFrame/Mainline/TotemFrame.lua:4–44` rescans slots when it receives this event.

## What it must do

- [ ] INFERRED (R88h142): On a simulation tick at or after a supplied totem's deadline, clear its slot and dismissal state, then publish a slot update once. Other occupied slots stay available until their own deadlines.
- [ ] The original display removes the expired icon and hides after the last slot expires.

- [ ] All clients: `GetTotemTimeLeft` and `DestroyTotem`; `GetTotemCannotDismiss` on all but Wrath, whose `FrameXML/TotemFrame.lua` does not call it. The stock classic frame (`Blizzard_UnitFrame/Classic/TotemFrame.lua`; Mists, not Era) destroys a totem at a right click.

## Tests asserting this spec

- `tests/totem_lifecycle_consumer.rs` (Retail, Forever, Mists).

## Out of scope

- UNKNOWN: Native event timing and order for simultaneous expiry.

## Forever shared remaining timer (70707)

**VERIFIED (R88h227):** `GetTotemTimeLeft` and the tooltip time-line builder use the same occupied-slot millisecond timer. The former converts to seconds; the latter formats the unsigned milliseconds. `GetTotemInfo` returns the raw start, duration and rate, and the original `Blizzard_UnitFrame/Mainline/TotemFrame.lua:23–34,70–92` sends raw start/duration to the cooldown. **VERIFIED (R88h227):** The time-left getter uses raw end minus clock, then divides by rate. On the occupied positive-duration configuration path, `GetTotemDuration()` receives the stored start, duration and rate. This is different from the original TotemFrame swipe, which receives the two raw times and uses rate 1. The two `original_*_swipe_and_duration_use_distinct_rates` cases observe the stock widget and independently read back the object configuration. Exact native rounding, `GetRemainingDuration()` results, and slot-expiry behavior remain **UNKNOWN**. `TotemDocumentation.lua:44–96` declares the separate queries.
