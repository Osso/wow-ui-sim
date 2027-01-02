# Conjured, binding, unique, quest, durability, class, level and description rows of an item tooltip

The rules are VERIFIED on Retail, PTR, Forever and Mists by the clean room answers 585 to 590, if a rule does not say INFERRED. On Wrath, Era and Anniversary all rules are INFERRED: they do as Mists.

## Data

- `tools/gen_item_details.py` writes `crates/sim-data-profile/data/item_details_<client>.bin` from `ItemSparse`: `Description_lang`, `MaxCount`, `AllowableClass`, `MaxDurability`, and six flags: conjured (`Flags_0` 0x2), begins a quest (`StartQuestID`), binds to the account (`Flags_0` 0x8000000), to the Battle.net account (`Flags_1` 0x20000), opens (`Flags_0` 0x4 without a `LockID`), has a text page (`PageID`; only in the files of Retail, PTR and Forever). Its build and its source hash are those of `items_<client>.bin`. Anniversary uses the file of Era.
- VERIFIED: the tables of Retail, PTR and Forever have no `MaxDurability`.
- `tools/gen_item_rules.py` writes the limit categories and the unique-equipped flag of each client. `ItemLimitCategory.Flags` 1: only equipped items count.

## What it must do

- [ ] Below the item level, in this order: conjured, binding, unique, begins a quest.
- [ ] Binding of an item that nobody owns, or that is not bound: pick up, equip, use (`Enum.ItemBind` 1 to 3), "Quest Item" (4, on Mists also 5). Without a binding, and for each other value, there is no row.
- [ ] An item with the account flag has the account texts instead. With "binds when equipped" they are the texts "until equipped". Mists has the Battle.net texts when both flags are set.
- [ ] A bound item is "Soulbound", "Quest Item", or bound to the account.
- [ ] Bound state, INFERRED, because the server sets it: an item that binds when picked up and a quest item are bound when the player has them. An item that binds when equipped is bound while it is worn and after it left the slot. Another item of the same kind is not.
- [ ] The row, `C_Item.IsBound`, `C_Item.IsBoundToAccountUntilEquip` and the bound value of a buyback item read this one state.
- [ ] The account bank takes an item with the account flag from the bulk deposit.
- [ ] Unique has two independent rows. The first: "Unique-Equipped" for the flag, else `MaxCount` 1, else `MaxCount` above 1 with the number. The items 122270 and 122284 never have it. The second: the limit category; bit 0 of its flags selects the text.
- [ ] Durability, classes, required level, in this order; [other requirements](tooltip-item-requirement-rows.md) stand between and behind them. On Retail, PTR and Forever they stand behind the effects, on the other clients between the sockets and the effects. In both, the remaining cooldown stands behind them.
- [ ] Durability: the supplied values of an owned item, else the full value of the table. Without both there is no row, thus none on Retail, PTR and Forever, whose source is UNKNOWN. The shown value is not above the maximum. The row is red at 0 only.
- [ ] Classes: the names in the mask that this client has, separated by a comma. A mask with all classes gives no row. The row is red when the class of the player is not in it.
- [ ] Required level: from level 2, red when the player is below it. All requirement rows have the type `UsageRequirement`; its use on Mists is INFERRED.
- [ ] Description: behind the effects, in quotes, gold, with the type `FlavorText`. An item that teaches a spell has it only in the line of that effect (INFERRED, answer 310, A; a glyph keeps the row). The line wrap, and the type on Mists, are INFERRED.
- [ ] An item that opens has the green row `ITEM_OPENABLE` ("<Right Click to Open>") behind the creator. INFERRED: an item with a lock does not: the simulator does not know whether the lock is open.
- [ ] Read hint (VERIFIED, answer 590): an item with a text page that does not open has the green row `ITEM_READABLE` when a player has it, else `ITEM_CAN_BE_READ`. It and the open hint stand behind the creator.

## Known gaps

- The specialization row; heirloom level ranges.
- The item flag that removes the quotes of a description, and the state of an owned letter that has a text without a page.
- The kind of a requirement (`TooltipDataUsageRequirementType`) is not in the line: its public field name is UNKNOWN.
- The quantity of a limit category that a bonus changes.
- The maximum durability of Retail, PTR and Forever.

## Implementation inventory

- `src/lua_api/globals/missing_surface/tooltip_info/item_detail_lines.rs`: the rows.
- `crates/sim-items/src/c_api/item_spell/item_limits.rs`: the unique rules.
- `src/c_api/item_spell/item_bound.rs`: the bound state.
- `crates/sim-data-profile/src/item_detail_table.rs`: the reader.

## Tests

- `tests/tooltip_item_spell/item_detail_lines.rs`
- `tools/test_gen_item_details.py` and the tests of the reader use one fixture.
