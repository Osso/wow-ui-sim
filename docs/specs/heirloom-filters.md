# Heirloom journal filters

Retail, Forever and Mists share collection-status and source filters. All are checked by default. The legacy individual getters/setters and `C_HeirloomInfo` aggregate queries and setters share the same state. The displayed counts and index queries exclude rows whose status or source is unchecked. `A_Admin.SetHeirloomItemSources(json)` supplies the item-ID to source-ID map and resets source checks; unassigned rows have no source restriction. A valid source is one supplied by the host. Without host input every Mists heirloom has source 1, as all rows of the Mists item data do (VERIFIED for build 5.5.4.71089); the other clients have no source. `SetDefaultFilters` resets collection and source checks.

INFERRED best guess from both pinned `HeirloomInfoDocumentation.lua` (Retail:10,19,43,52; Forever:10,19,52,61) and [Warcraft Wiki API index](https://warcraft.wiki.gg/wiki/API). `Blizzard_Collections/Mainline/Blizzard_HeirloomCollection.lua`:117–158,672–689 uses the default callback and filter functions. Forever's Classic consumer uses the individual getters and displayed count at 115–120,288,686–689.

**VERIFIED (Mists):** `Blizzard_Collections/Classic/Blizzard_HeirloomCollection.lua` calls `C_Heirloom.SetSearch` and the filter functions without a guard. The Mists documentation does not declare them. **INFERRED:** they act there as on Retail. The journal sets the player's class filter when the player is below the maximum level, so the Mists list then shows only heirlooms for that class. Test: `tests/mists_collections_panel.rs::mists_collections_search_and_filter_toys_and_heirlooms`.

## The full list

VERIFIED on Mists (clean room answer 345, part 6), INFERRED on Retail, PTR and Forever unless a point says more:

- [ ] `C_Heirloom.GetHeirloomItemIDs()` gives a table of all item IDs; the filters do not change it. The order is: item class; subclass, for armor the higher subclass first (plate, mail, leather, cloth); name by its bytes.
- [ ] `C_Heirloom.ShouldShowHeirloomHelp()` is true while the player owns a heirloom of the list (VERIFIED on Mists, Retail and Forever). It reads no CVar.
- [ ] `C_Heirloom.IsHeirloomSourceValid(source)`, Mists only: true if a heirloom of the list has that source. A value that is not a number, or is below 1, is a usage error.

Known gaps: the model has no upgrade chain (the client leaves out an item when a later one is owned), no "hide" flag, no data for the flag that sorts before the name, and no armor skills. Thus the client's other place for plate and mail, for a class that learns a heavier armor later, is not there. The index queries of the displayed list keep the order of the simulator's list.

Source: `crates/sim-housing/src/c_api/c_heirloom/list.rs`. Tests: `tests/heirloom_probes.rs`, `heirloom_ids_sort_by_class_subclass_and_name`, `mists_heirloom_order_and_sources_come_from_the_item_data`, `heirloom_help_shows_while_the_player_owns_a_listed_heirloom`.
