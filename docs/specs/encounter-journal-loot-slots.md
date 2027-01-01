# Retail Adventure Guide loot slots

The slot menu on the original instance Loot tab selects which encounter loot the Adventure Guide displays. It does not change the [separate Item Sets filters](loot-journal-item-set-filters.md).

## What it must do

- [ ] **VERIFIED (R88h243 native slot test):** A selected category keeps only matching loot entries. All Slots removes that restriction without changing the other loot checks.
- [ ] **VERIFIED (R88h243 client data):** Head, Wrist and Trinket use `ItemSlotFilterType.Head`, `.Wrist` and `.Trinket`; a known non-equipment item uses `.Other`. A row without a slot classification contributes no menu choice and can remain in All Slots.
- [x] Magisters' Terrace and Manaforge Omega must both offer Head and Wrist, display their corresponding items, and restore the unrestricted list when All Slots is selected.
- [ ] An item that several encounters of the selection drop is one entry. `EJ_GetNumEncountersForLootByIndex(index)` counts them, and `GetLootInfoByIndex(index, encounterIndex)` names each (VERIFIED on Retail and Forever, clean room 657). INFERRED: the entry has the place of the first encounter.
- [ ] `EJ_GetContentTuningID()` is the `MapDifficulty` tuning of the selected instance at the selected difficulty, otherwise 0. UNKNOWN: the second difficulty that the client tries.

## How it works

- [Audit 50 producer boundaries](../wiki/investigations/retail-visible-ui-audit50.md)

## Implementation inventory

- `src/c_api/c_encounter_journal_loot.rs`: classification and slot matching.
- `src/lua_api/globals/missing_surface/encounter_journal/loot.rs`: shared count and indexed projections.

## Tests asserting this spec

- `tests/ui_fix_69.rs`: original Loot tab, slot menu, and visible Head and Wrist rows in Terrace and Manaforge.
- Retail `Blizzard_EncounterJournal_Mainline.toc:4–8,14–15` selects `Mainline/Blizzard_EncounterJournal.lua:522–562,2956–2963`. `EncounterJournalDocumentation.lua:105,246,311` declares the getter, setter, and category enum.

## Known gaps (current cycle)

- **UNKNOWN:** The complete live loot menu for either instance at a specific difficulty or loot specialization.

## Out of scope

Item Sets class filtering, text search, and other profiles.
