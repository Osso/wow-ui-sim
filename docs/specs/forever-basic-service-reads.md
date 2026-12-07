# Forever basic service reads and tutorial choices

The Forever 70707 simulator projects supplied raid-list and warning data, converts display names for player links, and records tutorial start choices. The pinned generated declarations describe call shapes, not server policy.

## What it must do

- [ ] **INFERRED:** Return independent raid-list support and enabled flags. Start with both false until the host supplies a status through `A_Admin.SetRaidListStatus`. Notify the original Social UI when either flag changes. The original tab requires both flags.
- [ ] **INFERRED:** Convert the surname separator in a display name to the existing Forever link separator before the original modified-click player link submits a `/who` request. Do not change the realm suffix or names without a surname separator.
- [ ] Return the supplied deadly-debuff warning for the resolved spell if a player is present and the supplied condition passes. R88h196 verifies those criteria and positive thresholds for Forever 70707; no return on a miss and the Retail projection are INFERRED. `A_Admin.SetDeadlyDebuffInfo(spellID, warningText, priority [, criticalTimeRemainingMs, criticalStacks, soundKitID, conditionMet])` supplies the catalogue row independently of the aura. The simulator does not populate `UIDeadlyDebuff` automatically.
- [ ] **INFERRED:** Retain the ordered choices submitted by the original Forever tutorial buttons, including `false` for continue and `true` for skip. `A_Admin.GetTutorialStartChoices()` reads the local submissions; it does not send telemetry.

**VERIFIED declarations:** Forever `PartyInfoSystemStatusDocumentation.lua:11–36`, `NameUtilDocumentation.lua:11–23`, `SpellDocumentation.lua:106–119,1162–1171`, and `TutorialDocumentation.lua:28–36`; Retail `SpellDocumentation.lua:82–95`.

## How it works

- [Selected Forever consumers](../wiki/investigations/consumer-selection-and-red-proof.md)

## Implementation inventory

- `src/c_api/c_party_info/raid_list.rs` — raid-list status and event.
- `src/c_api/forever_tutorial_and_names.rs` — player link names and tutorial choice submissions.
- `src/c_api/c_spell_deadly_debuff.rs` — spell warning records and query.

## Tests asserting this spec

- `tests/forever_startup_services.rs` — selected Social UI tabs, player links, debuff warnings and tutorial buttons.

## Known gaps (current cycle)

- [ ] UNKNOWN: Native default availability, native warning catalog and unknown-input behavior, malformed name conversion, and tutorial telemetry acknowledgement.

## Out of scope

Actual telemetry transmission, server-backed raid listing, or automatic creation of harmful auras.
