# Encounter-event colour trigger enum

`Enum.EncounterEventColorTrigger` names where an encounter event colour is used. Reported missing in issue #89.

## What it must do

- [x] Publish `TextWarning` = 0, `TimelineEvent` = 1 and `TimelineEventHighlight` = 2, and no other member.
- [x] Publish `Enum.EncounterEventColorTriggerMeta` with `MinValue` 0, `MaxValue` 2 and `NumValues` 3.
- [x] Publish both tables on Retail, PTR, Forever, Mists, Era and Anniversary. Wrath has neither.

## Implementation inventory

- `src/lua_api/globals/enum_data/combat_system.rs`, `mod.rs` — values and profile gate.

## Tests asserting this spec

- `tests/encounter_event_color_trigger.rs` — exact members and metadata; absence on Wrath.

## Pinned evidence

VERIFIED: `Blizzard_APIDocumentationGenerated/EncounterEventsSharedDocumentation.lua` declares these values in the six profile caches named above. VERIFIED: the Wrath cache has no documentation addon and no `EncounterEvent` text; INFERRED from this: the Wrath client has no such enum.
