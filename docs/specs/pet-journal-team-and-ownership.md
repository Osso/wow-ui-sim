# Pet Journal team level and species ownership

## What it must do

- [ ] Retail `C_PetJournal.GetPetTeamAverageLevel()` averages the levels of owned pets in the current loadout and returns nil for an empty team.
- [ ] `C_PetJournal.GetOwnedBattlePetString(speciesID)` counts currently collected copies of that species and displays `ITEM_PET_KNOWN` with the supplied species limit. `A_Admin.SetPetSpeciesLimit(speciesID, limit)` supplies a positive limit for an existing catalog species. Without a supplied limit, return no values.

**VERIFIED:** no declaration for these names was found in the pinned Retail generated documentation. `Blizzard_SharedMapDataProviders_Mainline.toc` loads the AreaLabel provider (`AreaLabelDataProvider.lua:104–121`); `Blizzard_FrameXML.toc:124` loads `BattlePetTooltip.lua:42–48` on mainline. `Blizzard_PetBattleUI/Shared/Blizzard_PetBattleUI.lua:1272–1276` uses the localized `ITEM_PET_KNOWN` count/limit template. **INFERRED:** arithmetic mean over present loadout members, ownership format without inline coloring, absent limit and empty-team behavior. The exact native formatting, rounding and per-species cap policy are UNKNOWN.

## Tests

- `tests/blizzard_shared_map_data_providers_loads.rs`: original map label changes its relative pet level color.
- `tests/player_actions_consumers.rs`: original pet tooltip displays the current ownership count.
