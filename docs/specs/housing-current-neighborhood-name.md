# Current neighborhood name

`C_HousingNeighborhood.GetNeighborhoodName()` reports the current neighborhood, not a proposed rename or a separate bulletin-board response.

## What it must do

- [x] VERIFIED (Retail 70783 declaration and original UI): return a string used as the current-name label each time the rename dialog opens. VERIFIED (Forever 70707 native, R88h161): name resolution uses current world context.
- [ ] INFERRED: the host supplies the current name with `A_Admin.SetCurrentNeighborhoodName(name)`; the simulator returns an empty string before a host observation. An unresolved neighborhood in usable Forever native context can yield an empty string, but a universal native absent-context result is UNKNOWN.
- [ ] INFERRED: the pending input text and the validation result do not replace the current name. Only a new current-context observation updates the modeled getter.

## How it works

- [Housing location snapshot](../../src/c_api/c_housing/location.rs).

## Implementation inventory

- `src/c_api/c_housing/location.rs` — stores current name and registers its public getter and host setter.
- `src/lua_api/workarounds/temporary/housing_catalog_state.lua` — legacy-only default, not published for Retail or Forever.

## Tests asserting this spec

- `tests/api_gaps_48_consumers.rs::original_neighborhood_rename_dialog_reads_current_name` — opens the original dialog for two current-name snapshots.

## Known gaps

- [ ] UNKNOWN: native result without world context and rename completion/event timing. `NEIGHBORHOOD_NAME_VALIDATED` is validation, not completion (VERIFIED Retail consumer).

## Out of scope

- Server rename validation and transaction processing.

**VERIFIED (Retail 70783 selection):** `Blizzard_HousingBulletinBoard.toc:3–10` selects its standard LoD Lua/XML. `Blizzard_HousingBulletinBoard.xml:468` declares the dialog and `Blizzard_HousingBulletinBoard.lua:720–741` supplies the old name and handles validation. `HousingNeighborhoodUIDocumentation.lua:110–116` declares the getter in Retail and Forever caches. The original bulletin-board consumer is not selected for Forever Camelot.
