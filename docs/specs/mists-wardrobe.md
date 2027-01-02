# Mists wardrobe

The Appearances tab of the Mists collections journal shows 5.5.4 items and sets from the shared transmog model.

## What it must do

- [ ] Load every file that `Blizzard_Collections_Mists.toc` lists, without a Lua error.
- [ ] List items for each equipment slot and weapon type, one row for each look; a look is collected through any of its sources.
- [ ] List only the armor type of the player's class in armor slots. INFERRED: the Mists panel has no class menu.
- [ ] Search items by name and sets by name, label or description. The two searches are independent.
- [ ] Show the sets of the player's class and faction, their variants and their items.
- [ ] Answer the `C_Transmog`, `C_TransmogCollection` and `C_TransmogSets` queries of the panel with the documented Mists arguments and results, which match Retail.

## How it works

- [Wardrobe investigation](../wiki/investigations/appearances-wardrobe-api.md)
- Source and set rows: Wago DB2 exports of build 5.5.4.70268, written by `tools/gen_wardrobe.py --client mists`. The catalog holds all 701 sets and 24 looks for each cloak, shirt, tabard and weapon type.
- Collected state is authored: the example character owns the sets of the first two expansions and every second look outside the sets.
- INFERRED: DB2 source types 7, 8 and 10 map to filter entries 5, 6 and 7, from the order of the `TRANSMOG_SOURCE_<n>` strings.

## Implementation inventory

- `build/modern_retail_api.rs`: `collections_api`, the Retail, Forever and Mists gate.
- `crates/sim-data-profile/data/blizzard/wardrobe_mists.rs`: generated catalog.
- `crates/sim-base/src/lua_api/state/shipped_scenario/mists_wardrobe.rs`: example collection.
- `src/c_api/wardrobe_items.rs`: item names, quality and armor class.
- `src/c_api/collection_observation.rs`: favorites, source details and illusion texts.

## Tests asserting this spec

- `tests/mists_wardrobe_panel.rs`
- `tests/mists_collections_panel.rs::mists_collections_tabs_render`

## Known gaps (current cycle)

- [ ] No weapon illusions are supplied, so the enchant slots are empty.
- [ ] Weapon types are not restricted to the weapon skills of the class.

## Related tabs

The toy and heirloom tabs use the shared filter models: [toy filters](toy-box-filtering.md), [heirloom filters](heirloom-filters.md).

## Out of scope

- 3D item previews.
- Era, Anniversary and Wrath: no collections TOC of theirs loads a wardrobe.
