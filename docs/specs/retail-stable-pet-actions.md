# Retail stable pet actions and diet

VERIFIED: `SpecializationInfoDocumentation.lua:346`, `PetInfoDocumentation.lua:66,80`, and `StableInfoDocumentation.lua:51` declare the original commands and diet query. The original stable and static popup consumers pass pet numbers for mutation and a slot for diet lookup.

## What it must do

- [ ] The selected pet changes to the chosen specialization, including its matching modeled specialization abilities.
- [ ] Confirming a rename changes the selected pet name in both active and stable reads. Confirming release removes that pet and clears its old slot without removing any other pet.
- [ ] The original family tooltip shows the foods of the selected pet. VERIFIED: The enUS food names and family masks are the `ItemPetFood` and `CreatureFamily` rows for Retail `12.1.5.70783`; Cat has mask 3 and Wolf mask 1.
- [ ] INFERRED: Apply each accepted command to all copies with the supplied pet number, then notify `PET_STABLE_UPDATE` at the next timer boundary. VERIFIED (R88h171): the mask bit is `ItemPetFood` ID minus one. The native iterator order is UNKNOWN.

## Implementation inventory

- `crates/sim-housing/src/c_api/c_stable_info/commands.rs` mutates both existing roster projections.
- `src/c_api/c_stable_info/diet/` projects the original DB2 catalog onto the pet's supplied enUS family name.

## Tests asserting this spec

- `tests/retail_visible_ui_18.rs`: original specialization radio, rename and release confirmations, and family hover.

## Out of scope

- UNKNOWN: native nil-pet (summoned) commands, localization beyond the supplied enUS catalog, native acknowledgement and validation, and unobserved specialization IDs.
