# Set block of an item tooltip

## What it must do

- [ ] An item with a set shows the block directly after the item effects.
- [ ] The block has a blank row, the name with the worn and total pieces (`ITEM_SET_NAME`), and one row per piece, two spaces in front, in the order of the client.
- [ ] A set with a skill has its [row](tooltip-item-requirement-rows.md) between the name and the pieces.
- [ ] The name is `NORMAL_FONT_COLOR`, a worn piece `SET_ITEM_COLOR`, another piece `DISABLED_FONT_COLOR`. A worn variant (same set, same slot) counts for the listed piece of its slot.
- [ ] After a second blank row come the bonuses, by number of pieces. An active bonus is `FRIENDLY_STATUS_COLOR` (`ITEM_SET_BONUS`), another one gray with its number (`ITEM_SET_BONUS_GRAY`).
- [ ] A legacy set shows `ITEM_SET_LEGACY_INACTIVE_BONUS`, and none of its bonuses is active.
- [ ] A bonus of another specialization has no row. If all bonuses belong to other specializations, `ITEM_SET_BONUS_NO_VALID_SPEC` stands there.
- [ ] An item without a set has no block.

`tools/gen_item_sets.py` writes the sets of each client.

## Best-guess basis

- VERIFIED (clean room answers 310, C and 585): the position on Retail, PTR, Forever and Mists.
- VERIFIED (answer 591) on the same clients: the order name, pieces, bonuses, the colors of the pieces and the four strings of the bonuses. On Retail also the color of the name, the two spaces, the two blank rows and the color of an active bonus.
- VERIFIED: the pieces, bonuses, specializations and legacy flag of the client tables.
- INFERRED: the same colors and blank rows on the other clients, the gray of an inactive bonus, line types, line wrap, the rule for variants, when the rows for the specialization show, and all rules on Wrath, Era and Anniversary.

## Known gaps

- A piece that the client has no item for is left out and not counted.
- Bonuses of a hero talent tree have no row.
