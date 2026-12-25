# Encounter event records

`C_EncounterEvents` lists and describes encounter events. The simulator has no built-in catalog: the host supplies the records.

## What it must do

- [x] `A_Admin.SetEncounterEvent(encounterEventID, {spellID, severity, icons, iconFileID, enabled})` adds or replaces a record; without a table it removes the record. `spellID` is required. Omitted: `severity` 0, `icons` 0, `enabled` true, `iconFileID` the icon of the spell. A dispel type is a bit of `icons` (`Enum.EncounterEventIconmask`, for example `MagicEffect`).
- [x] VERIFIED (static reading of the Retail image, clean-room 264): `GetEventList` returns every record, disabled ones included.
- [x] INFERRED: the order is ascending ID.
- [x] VERIFIED (clean-room 264): `GetEventInfo` returns nothing for an unknown event; a zero icon reads as the icon of the spell (the `SpellMisc` source of that icon is INFERRED).

## Implementation inventory

- `src/c_api/c_encounter_events.rs`: records, queries and the `A_Admin` input.

## Tests asserting this spec

- `tests/encounter_events.rs::encounter_events_admin_input_supplies_the_records`
- `tests/encounter_events.rs::encounter_events_read_supplied_records`

## Known gaps (current cycle)

- [ ] The native rows of DB2 `EncounterEvent` (FileDataID 7571075) are not shipped, so on Retail and PTR `GetEventList` is empty until a host supplies records. VERIFIED (2026-12-25): the table has 893 rows in Retail 12.1.5.70961 and no rows in Mists 5.5.4.71089, Era 1.15.9.70576 and Forever 1.60.1.71139 (local install). Anniversary and Wrath: UNKNOWN.
- [ ] Not modeled (VERIFIED natively, clean-room 264): no `GetEventInfo` result for an event whose spell record is missing. The spell catalogue of the simulator is partial, so its absence proves nothing about the client; such an event is described, with icon 0 when none is supplied.
- [ ] UNKNOWN: whether `HasEventInfo` also needs the spell record (it does not need it here).
