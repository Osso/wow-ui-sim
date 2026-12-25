# Encounter-event colour trigger

`Enum.EncounterEventColorTrigger` names where an encounter event colour is used. Reported missing in issue #89. The colour calls take it (issue #93).

## What it must do

- [x] Publish `TextWarning` = 0, `TimelineEvent` = 1 and `TimelineEventHighlight` = 2, and no other member.
- [x] Publish `Enum.EncounterEventColorTriggerMeta` with `MinValue` 0, `MaxValue` 2 and `NumValues` 3.
- [x] Publish both tables on Retail, PTR, Forever, Mists, Era and Anniversary. Wrath has neither.
- [x] VERIFIED (declarations of the six profiles): `C_EncounterEvents.SetEventColor(encounterEventID, trigger, color)` and `GetEventColor(encounterEventID, trigger)`; `color` is a nilable `colorRGBA` with `ColorMixin`.
- [x] INFERRED: a read returns a new `ColorMixin` object.
- [x] INFERRED: the 12.0.7 `C_EncounterTimeline.GetEventColor` bridge reads the `TimelineEvent` colour.
- [x] VERIFIED (static reading of the Retail image, clean-room 264): three slots per event ID, one per trigger; a missing, non-numeric or undeclared trigger is an argument error in both calls; a `nil` or omitted `color` clears only that slot; `SetEventColor` does nothing for an unknown event; `GetEventColor` returns `nil` for an unset slot or an unknown event, else a `ColorMixin`; a write sends no event.
- [x] VERIFIED (Mists image, 264): both calls take the trigger. INFERRED: Era and Anniversary do too, and a missing trigger is an argument error on Mists. Their cached documentation declares the trigger.
- [x] INFERRED (264): a `color` of another type is an argument error.
- [ ] Not reproduced (VERIFIED, 264): native cuts the trigger to 8 bits before the range check, so 257 acts as 1. The simulator rejects it.
- [ ] UNKNOWN: Wrath has no declaration. The simulator registers the same calls there.
- [ ] Not modeled: no timeline event of the simulator carries an encounter event record, so an override does not reach `C_EncounterTimeline.GetEventColor` on 12.1 ([timeline colour](encounter-timeline-tracks.md)). Mists, Era and Anniversary declare the timeline query; the simulator has no timeline there.

## Implementation inventory

- `src/lua_api/globals/enum_data/combat_system.rs`, `mod.rs` — values and profile gate.
- `src/lua_api/globals/missing_surface/encounter_events.rs` — colour store per event and trigger.

## Tests asserting this spec

- `tests/encounter_event_color_trigger.rs` — exact members and metadata; absence on Wrath.
- `tests/encounter_events.rs` — colour round trip, clear and independence of the triggers.

## Pinned evidence

VERIFIED: `Blizzard_APIDocumentationGenerated/EncounterEventsSharedDocumentation.lua` declares these values in the six profile caches named above. VERIFIED: the Wrath cache has no documentation addon and no `EncounterEvent` text; INFERRED from this: the Wrath client has no such enum.
