# Duration, specialization, level, profession, disenchant, PvP level, socket, random and inactive effect rows of an item tooltip

Keys, colors, types and conditions are VERIFIED on Retail and Forever by the clean room answers 708 and 711, if a rule does not say INFERRED. The data is in `data/item_details` and `data/blizzard/item_states`, from `tools/gen_item_details.py` and `tools/gen_item_states.py`. Only Retail, PTR and Forever have these rows, except the level row. All have the type 0 and no wrap, if a rule does not say more.

## What it must do

- [ ] Duration, behind the durability: `ITEM_DURATION_SEC` up to 90 seconds, `_MIN` up to 5400, `_HOURS` up to 129600, else `_DAYS`, rounded up, in `HIGHLIGHT_FONT_COLOR`.
- [ ] Specialization of an artifact, behind the classes: `ITEM_REQ_SPECIALIZATION`, always red, type 43, with `requirementType` 13, `usable` false and `specID`. A player with that specialization does not see it.
- [ ] Required level, behind it: `ITEM_MIN_LEVEL`, type 43, red below the level, with `requirementType` 5 and `level`. Level 1 is no requirement. Retail and PTR hide a level that the player has, except for an heirloom and an item that binds when equipped. Forever and the older clients always show it.
- [ ] An heirloom with content tuning on Retail and PTR has `ITEM_LEVEL_RANGE_CURRENT` instead, also with `maxLevel`. The current level is the modifier 9 of the link, else the link level inside the range, else the level of the player. Only a player below the lowest level sees it red.
- [ ] Prospect and mill, behind the other requirements: `ITEM_PROSPECTABLE`, else `ITEM_MILLABLE`, for a player with a rank in the skill of the item. It is red below the needed rank, else in `HIGHLIGHT_FONT_COLOR`.
- [ ] Disenchant, behind the creator and the open and read hints, while a disenchant spell waits for an item: `ITEM_DISENCHANT_ANY_SKILL` in `CONTEXT_FEEDBACK_COLOR`, or `ITEM_DISENCHANT_NOT_DISENCHANTABLE` in red with the type 41.
- [ ] PvP item level, behind the effects: `PVP_ITEM_LEVEL_TOOLTIP` for a bonus list with the type 43, in `FRIENDLY_STATUS_COLOR`, wrapped, then a blank row of the type 1.
- [ ] Socket hint: `ITEM_SOCKETABLE` in `FRIENDLY_STATUS_COLOR` for an item with sockets that the player has, but not for an artifact. INFERRED: its place, behind the disenchant row.
- [ ] Random enchantment, behind the enchantments: `ITEM_RANDOM_ENCHANT` in `FRIENDLY_STATUS_COLOR`. A link has it only with a bonus list of the type 15.
- [ ] Inactive effects, behind the gems: `ITEM_LEGACY_INACTIVE_EFFECTS` in `ITEM_WOW_TOKEN_COLOR`, wrapped, for a flagged item and for an artifact that is not of the category 2.
- [ ] Other specializations, behind the equipment sets, only through `C_TooltipInfo.GetQuestItem` and `GetQuestLogItem`: a blank row of the type 1, then `FOR_SPECIALIZATION` for one name, or `FOR_OR_SPECIALIZATIONS` with `LIST_DELIMITER` between the leading names, gold and wrapped. It names the specializations of the class of the player. It is absent when the item is for the active one.

## Gaps

- The two weekly clocks (keystones, and items with the flag `0x400000`) are not modeled, so that these items have no duration row.
- The simulator has no time when an owned item ends: it shows its full duration (INFERRED).
- `ITEM_WRAPPED_BY` is not shown: the simulator has no giver of a wrapped item.
- `ITEM_DISENCHANT_MIN_SKILL` is not reachable: each row of the disenchant loot needs the rank 0.
- INFERRED: the three columns that exclude an item from disenchant are its instance and its zones. UNKNOWN: the two eligibility tests of the client.
- Jewelcrafting and Inscription are not professions of the simulator. Only the skill list of PTR can give them to the player, thus Retail shows no prospect or mill row. No item of Forever up to 30000 can be prospected.
- Forever has no content tuning and no bonus data, and no item with a socket or with inactive effects.

## Tests

`tests/item_condition_rows.rs`; the level row also in `tests/tooltip_item_spell/item_detail_lines.rs`.
