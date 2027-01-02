# Upgrade, quality, creator, lock, transmog, profession gear and refund rows of an item tooltip

Keys, colors, types and places are VERIFIED on Retail and Forever by the clean room answers 681-2, 681-3, 681-4, 681-6-9 and 704, if a rule does not say INFERRED. The data is in `data/blizzard/item_states` from `tools/gen_item_states.py`. Only Retail, PTR and Forever have these rows.

## What it must do

- [ ] Upgrade level, behind the item level: `ITEM_UPGRADE_TOOLTIP_FORMAT_STRING` with the name of the track, or `ITEM_UPGRADE_TOOLTIP_FORMAT` for a track without a name. It is gold with the type 32, and has `currentLevel`, `maxLevel` and, with a name, `trackStringID`. The level is the `SequenceValue` of the bonus list in its group. The maximum is the highest one of the entries without the flag 1. Forever has no upgrade data.
- [ ] Applied transmog of an owned item, behind "Cosmetic" and in front of the binding: `TRANSMOGRIFIED_HEADER`, the name of the item with the look, and `TRANSMOGRIFIED_ENCHANT` with the illusion (`TRANSMOGRIFY_COLOR`, type 0). INFERRED: Forever also names the item of a different secondary look.
- [ ] Lock, behind "begins a quest" and in front of the toy and slot rows: `LOCKED`, or `ENCRYPTED` for a lock with the lock type 20, then at most one requirement: the skill (`ITEM_MIN_SKILL` with the name of the lock type and the rank) or the key (`LOCKED_WITH_ITEM`, always in the highlight color). The heading and the skill are in `IMPOSSIBLE_DIFFICULTY_COLOR` with the type 41 for a player who cannot open the lock. INFERRED: the requirement is the first slot with a key or a rank, `EASY_DIFFICULTY_COLOR` is the color of a lock that he can open, and on Retail the spell Pick Lock opens each lock for lockpicking. UNKNOWN: the exact slots that the client skips.
- [ ] Profession gear (item class 19), in the place of the slot row: `PROFESSION_TOOL_TOOLTIP_LINE` for the inventory type 29, else `PROFESSION_ACCESSORY_TOOLTIP_LINE`, with the name of the subclass. It is red with the type 41 for a player without the profession. Nothing is on the right.
- [ ] Crafting quality, in front of the description: `PROFESSIONS_CRAFTING_QUALITY` with the small icon of the quality (`CraftingQualityAtlasSet`, data column 1), type 12, wrapped. The item modifier 38 wins over `Item.CraftingQualityID`. The markup has the height and the width of the atlas, and the offsets 0 and -1; UNKNOWN: if the client scales the size. INFERRED: column 1 is `IconSmall`. Forever has no quality data.
- [ ] Creator, behind the description and in front of the open and read hints: `ITEM_CREATED_BY`. The link of the item has the GUID of the creator; only the player's own GUID has a name.
- [ ] Refund time, behind the equipment sets and in front of the sell price: `REFUND_TIME_REMAINING` for an item that the player can still give back. It is in `REFUND_TOOLTIP_COLOR`. From 3660 seconds on it has hours and minutes, else one unit of `INT_SPELL_DURATION`. INFERRED: the strings of the hours and minutes, and the wrap.

## Gaps

- `BIND_TRADE_TIME_REMAINING` is not shown: the simulator has no state for the trade of a bound item (group loot, its time and its owners).
- `ITEM_VENDOR_STACK_BUY` is not shown: the client wants an offer with a `stackCount` above 1 (VERIFIED), and each offer of the simulator has 1.
- Forever shows no illusion row: the simulator has no catalog of illusions for it.
- `ITEM_WRITTEN_BY` is not shown: the simulator has no mark for a written item.
- The simulator has no mark for an opened lock, which hides the lock rows. An artifact can change the name of the applied look; this is not modeled.

## Tests

`tests/item_state_rows.rs`
