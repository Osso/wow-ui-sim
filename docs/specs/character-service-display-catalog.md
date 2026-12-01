# Retail character-service display catalog

Character Select uses the display catalog to decide which acquired service tokens appear. Display metadata and eligibility remain independent.

## What it must do

- [ ] `A_Admin.SetCharacterServiceDisplayCatalog(jsonArray)` supplies rows `{serviceID, isVAS, priority}`. The original Glue UI consumes these fields and sorts by priority in `Blizzard_GlueXML/Mainline/CharacterSelect.lua:1493–1499,1714–1740`; no generated declaration was found in the pinned cache. Native population and ordering are UNKNOWN.
- [ ] `C_CharacterServices.GetCharacterServiceDisplayInfo()` returns an independent array of supplied rows. The default and an explicitly cleared catalog are empty; row identity is the pair `(isVAS, serviceID)`. This host contract is INFERRED from the original consumer.
- [ ] The original Character Select shows an eligible expansion-trial token when its display row is present and removes it when the catalog is cleared; the display row itself grants no service or time.

## How it works

- [Character services and glue state](../wiki/investigations/retail-callback-inputs.md)

## Implementation inventory

- `src/c_api/scenario_observations/character_service_display.rs` — supplied rows and API projection.

## Tests asserting this spec

- `tests/glue_character_select.rs` — the original Character Select service refresh shows or removes the trial token with supplied durations and display rows.

## Out of scope

- Account purchases, assignment, entitlement, and WoW Forever display behavior.
