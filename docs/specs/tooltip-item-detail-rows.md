# Binding, unique, durability, class, level and description rows of an item tooltip

VERIFIED names the source. All other rules are INFERRED from public item tooltips and wait for the answers to the clean room questions 585 to 590. When they come, the "Soulbound" row and `C_Item.IsBound` must read one bound state.

## Data

- `tools/gen_item_details.py` writes `crates/sim-data-profile/data/item_details_<client>.bin` from `ItemSparse`: `Description_lang`, `MaxCount`, `AllowableClass`, `MaxDurability`. Its build and its source hash are those of `items_<client>.bin`. Anniversary uses the file of Era.
- VERIFIED: the tables of Retail, PTR and Forever have no `MaxDurability`.
- `tools/gen_item_rules.py` writes the limit categories and the unique-equipped flag of each client. `ItemLimitCategory.Flags` 1: only equipped items count.

## What it must do

- [ ] Binding, below the item level: the string of the `ItemBind` value (VERIFIED names: `Enum.ItemBind`). The values 0, 5 and 6 have no row.
- [ ] An owned item that binds when picked up, and a worn item that binds when equipped, are "Soulbound". The simulator has no bound state, and `C_Item.IsBound` still gives false.
- [ ] Unique, below the binding, one row: `MaxCount` 1, `MaxCount` above 1, limit category, unique-equipped flag, in this order. The largest number (2147483647) is no limit.
- [ ] Durability, classes, required level, in this order (VERIFIED on Retail and Mists, answer 310, C). On Retail, PTR and Forever they stand behind the effects, on the other clients between the sockets and the effects. In both, the remaining cooldown stands behind them. INFERRED for PTR, Forever, Wrath, Era and Anniversary.
- [ ] Durability: the supplied values of an owned item, else the full value of the table. Without both there is no row, thus none on Retail, PTR and Forever.
- [ ] Classes: the names in the mask that this client has, separated by a comma. A mask with all classes gives no row. The row is red when the class of the player is not in it.
- [ ] Required level: from level 2, red when the player is below it.
- [ ] Description: behind the effects, in quotes, gold, with line wrap and the type `FlavorText`.

## Known gaps

- Races, skill, reputation, enchantment and set rows; heirloom level ranges.
- The maximum durability of Retail, PTR and Forever.

## Implementation inventory

- `src/lua_api/globals/missing_surface/tooltip_info/item_detail_lines.rs`: the rows.
- `src/c_api/item_spell/item_limits.rs`: the unique rules.
- `crates/sim-data-profile/src/item_detail_table.rs`: the reader.

## Tests

- `tests/tooltip_item_spell/item_detail_lines.rs`
- `tools/test_gen_item_details.py` and the tests of the reader use one fixture.
