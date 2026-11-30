# Shared upgrade distributions

INFERRED: Retail's original `Blizzard_GlueXML_Mainline.toc:50` selects `Mainline/CharacterServices.lua:923–936`. It enumerates `C_SharedCharacterServices.GetUpgradeDistributions()` by boost type. `Blizzard_ClassTrialSecure/Blizzard_ClassTrialSecure.lua:3–4` reads the `amount` field. The pinned generated documentation does not declare this member.

## What it must do

- [ ] Return a fresh table keyed by supplied boost type with the supplied integer amount in each row.
- [ ] The original Glue boost selection must distinguish inventories with different boost types.
- [ ] An empty scenario inventory returns an empty table; this is not a native default claim.

## How it works

- [Character upgrade context](queued-character-upgrade.md)

## Implementation inventory

- `src/c_api/c_shared_character_services.rs`: supplied inventory and query.

## Tests asserting this spec

- `tests/glue_character_select.rs`: `retail_shared_upgrade_inventory_drives_original_glue_selection`.

## Known gaps (current cycle)

- [ ] Native inventory and purchase lifecycle are unknown.

## Out of scope

- Forever and earlier client inventory publication; the Retail Glue selection path is not selected on Camelot.
