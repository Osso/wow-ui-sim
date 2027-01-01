# Character creation selection inputs

INFERRED: `C_CharacterCreation` exposes the selected character creation type, sex, and timerunning season through simulator-owned state on Retail and Forever. These are separate from the in-create flag and account-wide timerunning availability.

## What it must do

- [ ] INFERRED: `GetCharacterCreateType` returns the current selected `Enum.CharacterCreateType`; `SetCharacterCreateType` updates it. The simulator keeps its previous Normal initialization. VERIFIED (consumer): Retail `Blizzard_GlueXML_Mainline.toc:6–7,50` and Forever `Blizzard_GlueXML.toc:15,102` select `Mainline/CharacterServices.lua:905–915`. The original upgrade and trial-boost predicates distinguish the two types and the reset sets Normal.
- [ ] INFERRED: `SetTimerunningSeasonID` stores the chosen season ID, or clears it on nil. `IsTimerunningEnabled` reports presence of that selection, not the account's currently active season. VERIFIED (consumer): Retail `Blizzard_CharacterCreate.lua:1407–1424` and Forever `Camelot/Blizzard_CharacterCreate.lua:1541–1558` select the faction for a neutral race with a timerunning season. The original Retail `CharacterSelectUtil.lua:58–59` sets the creation type and season together.
- [ ] INFERRED: `SetSelectedSex` updates the selected sex and `GetSelectedSex` reads it; the initial scenario is the pre-existing male value (0). Keep the existing altered-form reset when the selected race has no altered model and use the selected sex in the supplied default-facing lookup. VERIFIED (consumer): Retail `Blizzard_CharacterCreate.lua:1663–1665,1702–1711`; Forever `Camelot/Blizzard_CharacterCreate.lua:1812–1813,1868–1877` update and read this selection.
- [ ] VERIFIED (profile selection): Retail `Blizzard_CharacterCreate.toc:2–6` selects the original file. Forever `Blizzard_CharacterCreate.toc:2–10` selects the Camelot file. Other profiles retain the existing workaround.

## How it works

- [Character-create altered form](character-create-altered-form.md)
- [Character-create mode](character-create-mode.md)

## Implementation inventory

- `src/c_api/c_character_creation.rs` — selected-state queries and setters, default-facing lookup.
- `crates/sim-base/src/lua_api/state/sim_state.rs` — three host inputs.
- `src/lua_api/workarounds/temporary/character_create_defaults.rs` — legacy profile behavior only for these selections.

## Tests asserting this spec

- `tests/glue_character_select.rs::original_character_upgrade_checks_track_creation_type`
- `tests/glue_character_select.rs::original_create_faction_tracks_selected_timerunning_season`
- `tests/glue_character_select.rs::original_character_sex_selection_updates_host_state`

## Known gaps (current cycle)

- [ ] UNKNOWN: Native validation, initialization and reset lifecycle for these queries. No declarations for these specific character creation members were found in the pinned generated API documentation (the same-named `C_BarberShop.SetSelectedSex` is a different member).

## Out of scope

- Actual account entitlements, valid character templates or season IDs, and 3D rendering.
