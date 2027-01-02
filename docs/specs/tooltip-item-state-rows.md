# Upgrade, quality, creator, lock, transmog, profession gear, refund and stack rows of an item tooltip

Keys, colors, types and places are VERIFIED on Retail and Forever by the clean room answers 681-2, 681-3, 681-4 and 681-6-9, if a rule does not say INFERRED. The data is in `data/item_states` from `tools/gen_item_states.py`. Only Retail, PTR and Forever have these rows.

## What it must do

- [ ] Upgrade level, behind the item level: `ITEM_UPGRADE_TOOLTIP_FORMAT_STRING` with the name of the track, or `ITEM_UPGRADE_TOOLTIP_FORMAT` for a track without a name. It is gold with the type 32, and has `currentLevel`, `maxLevel` and, with a name, `trackStringID`. INFERRED: the level is the `SequenceValue` of the bonus list in its group, and the maximum is the highest one. Forever has no upgrade data.
- [ ] Applied transmog of an owned item, behind "Cosmetic" and in front of the binding: `TRANSMOGRIFIED_HEADER`, the name of the item with the look, and `TRANSMOGRIFIED_ENCHANT` with the illusion (`TRANSMOGRIFY_COLOR`, type 0). INFERRED: Forever also names the item of a different secondary look.
- [ ] Lock, behind "begins a quest" and in front of the toy and slot rows: `LOCKED`, or `ENCRYPTED` for a lock with the lock type 20, gold.
- [ ] Profession gear (item class 19), in the place of the slot row: `PROFESSION_TOOL_TOOLTIP_LINE` for the inventory type 29, else `PROFESSION_ACCESSORY_TOOLTIP_LINE`, with the name of the subclass. It is red with the type 41 for a player without the profession. Nothing is on the right.
- [ ] Crafting quality, in front of the description: `PROFESSIONS_CRAFTING_QUALITY` with the chat icon of the quality, type 12, wrapped. The item modifier 38 wins over `Item.CraftingQualityID`. INFERRED: the markup is that of `Professions.GetChatIconMarkupForQuality`, and each getter shows the row. Forever has no quality data.
- [ ] Creator, behind the description: `ITEM_CREATED_BY`. The link of the item has the GUID of the creator; only the player's own GUID has a name.
- [ ] Refund time, behind the equipment sets and in front of the sell price: `REFUND_TIME_REMAINING` for an item that the player can still give back. INFERRED: the form of the time (two units, as an item cooldown) and the color `BATTLENET_FONT_COLOR`.
- [ ] The tooltip of a merchant offer that stacks ends with `ITEM_VENDOR_STACK_BUY`. INFERRED: the condition, the place and the green color.

## Gaps

- The rows that say what opens a lock (`LOCKED_WITH_ITEM`, the skill) are not shown: their conditions are UNKNOWN.
- `BIND_TRADE_TIME_REMAINING` is not shown: the simulator has no trade time of an item.
- `ITEM_WRITTEN_BY` is not shown: the simulator has no mark for a written item.

## Tests

`tests/item_state_rows.rs`
