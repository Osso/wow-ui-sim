# Encounter-event colour trigger

`Enum.EncounterEventColorTrigger` names where an encounter event colour is used. Reported missing in issue #89. The colour calls take it (issue #93).

## What it must do

- [x] Publish `TextWarning` = 0, `TimelineEvent` = 1 and `TimelineEventHighlight` = 2, and no other member.
- [x] Publish `Enum.EncounterEventColorTriggerMeta` with `MinValue` 0, `MaxValue` 2 and `NumValues` 3.
- [x] Publish both tables on Retail, PTR, Forever, Mists, Era and Anniversary. Wrath has neither.
- [x] VERIFIED (declarations of the six profiles): `C_EncounterEvents.SetEventColor(encounterEventID, trigger, color)` and `GetEventColor(encounterEventID, trigger)`; `color` is a nilable `colorRGBA` with `ColorMixin`.
- [x] INFERRED from those declarations: each trigger of an event holds its own colour, a nil `color` clears only that trigger, and a read returns a new `ColorMixin` object.
- [x] INFERRED: the 12.0.7 `C_EncounterTimeline.GetEventColor` bridge reads the `TimelineEvent` colour.
- [ ] UNKNOWN: native behaviour for a missing or undeclared trigger and for an unknown event ID. The simulator ignores a write without a trigger or for an unknown event, and returns no value on a miss.
- [ ] UNKNOWN: Wrath has no declaration. The simulator registers the same signature there.

## Implementation inventory

- `src/lua_api/globals/enum_data/combat_system.rs`, `mod.rs` — values and profile gate.
- `src/lua_api/globals/missing_surface/encounter_events.rs` — colour store per event and trigger.

## Tests asserting this spec

- `tests/encounter_event_color_trigger.rs` — exact members and metadata; absence on Wrath.
- `tests/encounter_events.rs` — colour round trip, clear and independence of the triggers.

## Pinned evidence

VERIFIED: `Blizzard_APIDocumentationGenerated/EncounterEventsSharedDocumentation.lua` declares these values in the six profile caches named above. VERIFIED: the Wrath cache has no documentation addon and no `EncounterEvent` text; INFERRED from this: the Wrath client has no such enum.
