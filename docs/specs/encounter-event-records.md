# Encounter event records

`C_EncounterEvents` lists and describes encounter events. Retail and PTR start with the rows of DB2 `EncounterEvent`; the host can change them.

## What it must do

- [x] VERIFIED (wago.tools exports, 2026-12-25): every Retail environment starts with the 893 rows of DB2 `EncounterEvent` (FileDataID 7571075) of 12.1.5.70783, the build of the pinned Retail UI; PTR with the 893 rows of 12.1.7.70493. The two differ in the `spellID` of records 692 and 718.
- [x] Mists, Era and Forever start empty: VERIFIED (2026-12-25, local install) no rows in Mists 5.5.4.71089, Era 1.15.9.70576 and Forever 1.60.1.71139. Anniversary starts empty: INFERRED from Era. Wrath starts empty: UNKNOWN.
- [x] A change of a record stays in its environment. A new environment starts with the rows again.
- [x] VERIFIED (wago.tools `SpellMisc` exports of the same two builds): 870 of the 879 spells of the rows have an icon, taken from the default difficulty (31 spells have more than one `SpellMisc` row; their icons do not differ). The icon applies when the record has none of its own. Other APIs do not report these spells.
- [x] A supplied record takes no icon from the row that it replaces: without `iconFileID`, the icon is that of its own spell, from the spell catalogue or from the encounter icons, else 0.
- [x] `A_Admin.SetEncounterEvent(encounterEventID, {spellID, severity, icons, iconFileID, enabled})` adds or replaces a record, also over a row of the client; without a table it removes the record. `spellID` is required. Omitted: `severity` 0, `icons` 0, `enabled` true, `iconFileID` the icon of the spell. A dispel type is a bit of `icons` (`Enum.EncounterEventIconmask`, for example `MagicEffect`).
- [x] VERIFIED (static reading of the Retail image, clean-room 264): `GetEventList` returns every record, disabled ones included.
- [x] INFERRED: the order is ascending ID.
- [x] VERIFIED (clean-room 264): `GetEventInfo` returns nothing for an unknown event; a zero icon reads as the icon of the spell (the `SpellMisc` source of that icon is INFERRED).
- [x] VERIFIED (clean-room 264; wago.tools `SpellName` exports of the builds of the rows): `GetEventInfo` returns nothing for rows 72, 371, 383, 417, 418, 449, 450 and 968, whose spells have no record. `GetEventList` lists them.
- [x] A host record is always described, also over one of these 8 rows. The spell catalogue of the simulator is partial, so a spell that it lacks has a record with `iconFileID` 0, not no result.

## Implementation inventory

- `src/c_api/c_encounter_events.rs`: records, queries and the `A_Admin` input.
- `tools/gen_encounter_events.py`: writes `crates/sim-data/data/encounter_events.rs` from `EncounterEvent.csv`, `SpellMisc-encounter-event-subset.csv` and `SpellName-encounter-event-subset.csv` in `data/db2/<profile>-<build>/`. With `--{retail,ptr}-spellmisc` or `--{retail,ptr}-spellname` it first rewrites that subset from a full export of the same build.

## Tests asserting this spec

- `tests/encounter_events.rs::encounter_events_admin_input_supplies_the_records`
- `tests/encounter_events.rs::encounter_events_read_supplied_records`
- `tests/encounter_events.rs::encounter_events_native_rows_are_listed` (Retail, PTR)
- `tests/encounter_events.rs::encounter_events_admin_changes_native_rows_per_environment` (Retail, PTR)
- `tests/encounter_events.rs::encounter_events_list_is_empty_without_native_rows` (other clients)

## Known gaps (current cycle)

- [ ] UNKNOWN: the native icon of row 1091 (spell 1322161), which has a spell record and no `SpellMisc` row; the simulator reads 0.
- [x] VERIFIED (clean-room 265): `HasEventInfo` and the color and sound setters need only the row, not the spell record. So `HasEventInfo` returns true for the 8 rows.
