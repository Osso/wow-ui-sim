# Equipped profession-bag classification

Retail's selected `Blizzard_UIPanels_Game_Mainline.toc:37` loads `Mainline/ContainerFrame.lua:90–99`. Its original filter-menu policy queries `IsInventoryItemProfessionBag("player", inventorySlot)` before offering a bag filter menu. R88h114 found no generated declaration or native occupied-slot classification criteria.

## What it must do

- [ ] INFERRED: the host supplies profession-bag item IDs. For an occupied player slot, the query compares the equipped item ID with that set. An unsupplied occupied item is not classified.
- [ ] VERIFIED prior Retail 12.1.5 evidence: a valid empty player inventory slot returns zero values, not Boolean false.
- [ ] The original filter-menu policy excludes an equipped profession bag but allows an ordinary bag in the same container slot. Removing the equipped bag restores the empty-slot behavior.

## Implementation inventory

- `src/lua_api/globals/real/global_observations.rs` — supplied classification and query.
- `src/lua_api/globals/inventory_probes.rs` — shared equipment/bag item identity.
- [Host input](../admin-api/scenario-observations.md#client-and-player-global-observations).

## Tests asserting this spec

- `tests/empty_profession_bag_filter_consumer.rs` — selected original filter-menu policy and prior empty-slot return boundary.

## Known gaps

- [ ] Native category criteria, non-player behavior and Forever publication/selection are unverified. Preserve existing other-profile compatibility.
