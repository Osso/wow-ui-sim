# Pet Journal team level and species ownership

## What it must do

- [ ] Retail `C_PetJournal.GetPetTeamAverageLevel()` gives the average level of the owned pets in the current loadout as an integer, and 0 for an empty team (VERIFIED: clean-room answer 651i).
- [ ] Forever has `GetOwnedBattlePetString`, `PetCanBeReleased` and `GetSummonRandomFavoritePetGUID` of Retail too. It has no spell 119467 (VERIFIED: SpellName 1.60.1.70707), which opens the first loadout slot; INFERRED: thus each slot is locked, `SetPetLoadOutInfo` changes nothing and `GetPetTeamAverageLevel` returns 0.
- [ ] `C_PetJournal.GetOwnedBattlePetString(speciesID)` counts currently collected copies of that species and displays `ITEM_PET_KNOWN` with the supplied species limit. `A_Admin.SetPetSpeciesLimit(speciesID, limit)` supplies a positive limit for an existing catalog species. Without a supplied limit, return no values.

**VERIFIED:** no declaration for these names was found in the pinned Retail generated documentation. `Blizzard_SharedMapDataProviders_Mainline.toc` loads the AreaLabel provider (`AreaLabelDataProvider.lua:104–121`); `Blizzard_FrameXML.toc:124` loads `BattlePetTooltip.lua:42–48` on mainline. `Blizzard_PetBattleUI/Shared/Blizzard_PetBattleUI.lua:1272–1276` uses the localized `ITEM_PET_KNOWN` count/limit template. **INFERRED:** arithmetic mean over present loadout members, ownership format without inline coloring, absent limit and empty-team behavior. The exact native formatting, rounding and per-species cap policy are UNKNOWN.

## Loadout ability selection

- [ ] **INFERRED (R88h210):** Retail `C_PetJournal.SetAbility(loadoutSlot, abilitySlot, abilityID)` changes only the selected slot when an owned pet knows the unlocked choice for that position. Invalid selections leave the loadout unchanged. The read reflects the change before the picker redraws. The simulator reuses `PET_JOURNAL_LIST_UPDATE`; native notification and rejection contracts are UNKNOWN.

**VERIFIED:** `Blizzard_Collections_Mainline.toc:6,10,16` selects `Shared/Blizzard_PetCollection.xml:773–783` and `Shared/Blizzard_PetCollection.lua:436–520,524–529`. They call the setter, pair the catalog entries, and read back the choice. The selected generated documentation declares the loadout read at `PetJournalInfoDocumentation.lua:182–198`, but does not declare `SetAbility`.

## Owned pet chat link

- [ ] **VERIFIED (R88h210, Retail):** A link wraps the localized creature name (not the custom name) in a quality color and reset. Its payload is species, level, raw quality, max health, power, speed, formatted pet GUID and the pet-info display ID. No owned match returns zero values; an owned match without the source data returns an empty string.
- [ ] VERIFIED (clean-room answer 177, Retail 70688): the color is the named quality token `|cnIQ<quality>:`, not a hex color. INFERRED for PTR.
- [ ] **INFERRED:** The simulator reads its current catalog name, stats, and journal display ID projection. The projected display ID is not a claim about the live creature display dataset.

**VERIFIED:** The selected row calls the getter at `Shared/Blizzard_PetCollection.lua:968–987`. It is not declared in the selected generated documentation. `Blizzard_FrameXML.toc:124` selects `BattlePetTooltip.lua:3–10`, which reads the six numeric fields and a display name.

## Classic ownership filters (Forever)

- [ ] **VERIFIED (R88h218):** default and reset enable Collected and Not Collected. Each legacy `SetFilterChecked` changes only its selected category. `IsFilterChecked` reads that bit. The first `GetNumPets` result counts displayed rows; the second counts owned pets independently.
- [ ] **INFERRED:** both off displays zero rows while retaining the owned count; the simulator dispatches `PET_JOURNAL_LIST_UPDATE` after an effective filter change. Exact native both-off count and event count/timing are UNKNOWN.

**VERIFIED consumer:** `Blizzard_Collections.toc:27–31` selects `Classic/Blizzard_PetCollection.lua:89–109,329–342,710–723`. The two legacy filter names are not declared in the pinned generated PetJournal documentation.

## Tests

- `tests/retail_visible_ui_42.rs::original_pet_rows_insert_two_distinct_chat_links`: preservation of two distinct owned links from all four original Retail controls (row, drag button, loadout drag button, pet card). **VERIFIED (70688/70783 original UI):** each passes a pet GUID to `C_PetJournal.GetBattlePetLink`, not a journal index to the nonbattlepet getter. The fixture captions use species 39 Mechanical Squirrel and 87 Sprite Darter Hatchling; the stats are simulator scenario values.
- `tests/retail_visible_ui_42.rs::original_pet_picker_keeps_each_unlocked_alternate_checked`: original picker changes both loadouts and retains each checked alternate.
- `tests/blizzard_shared_map_data_providers_loads.rs`: original map label changes its relative pet level color.
- `tests/player_actions_consumers.rs`: original pet tooltip displays the current ownership count.

- `tests/forever_visible_ui_16.rs::original_pet_ownership_filter_menu`: each actual Classic menu checkbox, filtered list counts, and both-off/restored state.
