# Encounter event records

`C_EncounterEvents` lists and describes encounter events. Retail and PTR start with the rows of DB2 `EncounterEvent`; the host can change them.

## What it must do

- [x] VERIFIED (wago.tools exports, 2026-12-25): every Retail environment starts with the 893 rows of DB2 `EncounterEvent` (FileDataID 7571075) of 12.1.5.70783, the build of the pinned Retail UI; PTR with the 893 rows of 12.1.7.70493. The two differ in the `spellID` of records 692 and 718.
- [x] Mists, Era and Forever start empty: VERIFIED (2026-12-25, local install) no rows in Mists 5.5.4.71089, Era 1.15.9.70576 and Forever 1.60.1.71139. Anniversary starts empty: INFERRED from Era. Wrath starts empty: UNKNOWN.
- [x] A change of a record stays in its environment. A new environment starts with the rows again.
- [x] `A_Admin.SetEncounterEvent(encounterEventID, {spellID, severity, icons, iconFileID, enabled})` adds or replaces a record, also over a row of the client; without a table it removes the record. `spellID` is required. Omitted: `severity` 0, `icons` 0, `enabled` true, `iconFileID` the icon of the spell. A dispel type is a bit of `icons` (`Enum.EncounterEventIconmask`, for example `MagicEffect`).
- [x] VERIFIED (static reading of the Retail image, clean-room 264): `GetEventList` returns every record, disabled ones included.
- [x] INFERRED: the order is ascending ID.
- [x] VERIFIED (clean-room 264): `GetEventInfo` returns nothing for an unknown event; a zero icon reads as the icon of the spell (the `SpellMisc` source of that icon is INFERRED).

## Implementation inventory

- `src/c_api/c_encounter_events.rs`: records, queries and the `A_Admin` input.
- `tools/gen_encounter_events.py`: writes `crates/sim-data/data/encounter_events.rs` from the CSV files `data/db2/<profile>-<build>/EncounterEvent.csv`.

## Tests asserting this spec

- `tests/encounter_events.rs::encounter_events_admin_input_supplies_the_records`
- `tests/encounter_events.rs::encounter_events_read_supplied_records`
- `tests/encounter_events.rs::encounter_events_native_rows_are_listed` (Retail, PTR)
- `tests/encounter_events.rs::encounter_events_admin_changes_native_rows_per_environment` (Retail, PTR)
- `tests/encounter_events.rs::encounter_events_list_is_empty_without_native_rows` (other clients)

## Known gaps (current cycle)

- [ ] VERIFIED (2026-12-25): the spell catalogue of the simulator has none of the 879 spells of these rows (Retail and PTR), so a row without its own icon reads `iconFileID` 0. Native reads the icon of the spell.
- [ ] Not modeled (VERIFIED natively, clean-room 264): no `GetEventInfo` result for an event whose spell record is missing. The spell catalogue of the simulator is partial, so its absence proves nothing about the client; such an event is described, with icon 0 when none is supplied.
- [ ] UNKNOWN: whether `HasEventInfo` also needs the spell record (it does not need it here).
