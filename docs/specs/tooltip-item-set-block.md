# Set block of an item tooltip

## What it must do

- [ ] An item with a set shows the block directly after the item effects.
- [ ] The block has a blank row, the name with the worn and total pieces (`ITEM_SET_NAME`), and one row per piece, two spaces in front, in the order of the client.
- [ ] A worn piece is light yellow, another piece gray. A worn variant (same set, same slot) counts for the listed piece of its slot.
- [ ] After a second blank row come the bonuses, by number of pieces. An active bonus is green (`ITEM_SET_BONUS`), another one gray with its number (`ITEM_SET_BONUS_GRAY`).
- [ ] A legacy set shows `ITEM_SET_LEGACY_INACTIVE_BONUS`, and none of its bonuses is active.
- [ ] A bonus of another specialization has no row. If all bonuses belong to other specializations, `ITEM_SET_BONUS_NO_VALID_SPEC` stands there.
- [ ] An item without a set has no block.

`tools/gen_item_sets.py` writes the sets of each client.

## Best-guess basis

- VERIFIED (clean room answer 310, C): the position on Retail and Mists. The other clients are INFERRED.
- VERIFIED: the strings, and the pieces, bonuses, specializations and legacy flag of the client tables.
- INFERRED: colors, blank rows, line types, the rule for variants, and the rows for the specialization.

## Known gaps

- A piece that the client has no item for is left out and not counted.
- Bonuses of a hero talent tree have no row.
