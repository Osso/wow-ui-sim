# Item level row of an item tooltip

## What it must do

- [ ] The row shows `ITEM_LEVEL` with the level of the item, below the name.
- [ ] Only equippable items and artifact relics have the row. A Hearthstone has none. INFERRED.
- [ ] Era and Anniversary never show the row. INFERRED.
- [ ] Wrath shows the row only with its option `showItemLevel`. VERIFIED: stock `InterfaceOptionsPanels.lua` has the option.

## Implementation inventory

- `src/lua_api/globals/missing_surface/tooltip_info/item_level_line.rs`: the rule and the row.

## Tests

- `tests/tooltip_item_spell/item_level_line.rs`: equippable or not, clients, the Wrath option.
- `tests/tooltip_socketed_relic.rs`: a relic keeps the row.
