# Item level row of an item tooltip

## What it must do

- [ ] The row shows `ITEM_LEVEL` with the level of the item, below the name.
- [ ] The item class decides, not the slot (VERIFIED on Retail, PTR, Forever and Mists, clean room answer 583): weapon, armor, reagent and projectile have the row. A Hearthstone and a bag have none.
- [ ] Retail, PTR and Forever also show it for profession equipment and artifact relics, but not for a keystone. INFERRED: that the reagent without the row is the keystone.
- [ ] The row has the normal color; on Wrath the highlight color (INFERRED for Mists and Wrath).
- [x] On Retail, PTR and Forever the line has the field `itemLevel`.
- [ ] Era and Anniversary never show the row. INFERRED.
- [ ] Wrath shows the row only with its option `showItemLevel`. VERIFIED: stock `InterfaceOptionsPanels.lua` has the option.

## Known gaps

- `ITEM_LEVEL_ALT`, `ITEM_LEVEL_PLUS` and the field `actualItemLevel`: the simulator has one level for an item.

## Implementation inventory

- `crates/sim-items/src/lua_api/globals/missing_surface/tooltip_info/item_level_line.rs`: the rule and the row.

## Tests

- `tests/tooltip_item_spell/item_level_line.rs`: item classes, color, line field, clients, the Wrath option.
- `tests/tooltip_socketed_relic.rs`: a relic keeps the row.
