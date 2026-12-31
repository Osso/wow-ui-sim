# Enchantment row of an item tooltip

## What it must do

- [ ] An item with a permanent enchantment has one row of the type `ItemEnchantmentPermanent` (15), after the stats and resistances and before the sockets and the effects.
- [ ] The enchantment is the second field of the item link: of the shown link, or of the link of the bag or worn item. A catalog item has none.
- [ ] Retail, PTR, Forever and Mists: `ENCHANTED_TOOLTIP_LINE` with the text. Wrath, Era and Anniversary: only the text.
- [ ] The text is the name in `SpellItemEnchantment`; its amounts follow the rules of the [gem lines](tooltip-item-sockets.md).
- [ ] The row is green (`FRIENDLY_STATUS_COLOR`). It is red when the player lacks the skill or the level of the enchantment.
- [ ] Behind a red row stands one red row of the type 0 for each thing that the player lacks: `ENCHANT_ITEM_MIN_SKILL` with the rank (`ENCHANT_ITEM_REQ_SKILL` for rank 0), then `ENCHANT_ITEM_REQ_LEVEL`.
- [ ] A worn weapon with a temporary enchantment has a white row of the type 0 behind them: `ITEM_ENCHANT_TIME_LEFT_<unit>` with the name and the time that is left; without a time only the name. It is red, with the same rows behind it, when the player lacks something.
- [ ] The time is one unit, rounded up. Retail, PTR and Forever change to the next unit after 90 seconds, 90 minutes and 36 hours; Mists at 60 seconds and after 59 minutes and 23 hours.
- [ ] The charges of a temporary enchantment stand behind the time in the same row: `ITEM_SPELL_CHARGES`.

## Best-guess basis

- VERIFIED on Retail, PTR and Forever (clean room answers 585 and 592): the position, the string and the type.
- VERIFIED on Mists: the position. INFERRED: the string and the type.
- VERIFIED on Retail (answer 592): the red row, the strings of the skill and of the level, and the strings of a temporary enchantment.
- VERIFIED on Retail, PTR, Forever and Mists (answer 627): the skill row and the level row, in this order, stand there only when they are not met; the color and the time of the temporary enchantment; its charges in the same row.
- INFERRED: the temporary enchantment stands behind the permanent one; its charges stand in brackets; its rows of missing things.
- Not made: the gray row of an inactive enchantment, whose condition is UNKNOWN.
- INFERRED: the green, the player level for the amounts, and all rules on Wrath, Era and Anniversary.

## Known gaps

- Bag items have no temporary enchantment: the simulator keeps it for the weapon slots only.
- Retail, PTR and Forever give the rows that they build for a socket enchantment the type 30. Which gems have such rows is UNKNOWN, so the gem line keeps the type 3.
- An enchantment whose amount depends on the player has no row (`data/socket_texts/provenance.json` has the IDs).

## Implementation

- `src/lua_api/globals/missing_surface/tooltip_info/enchantment_line.rs`, `src/socket_texts.rs`, `tools/gen_socket_texts.py`.

## Tests

- `tests/tooltip_item_spell/enchantment_line.rs`, `tools/test_gen_socket_texts.py`.
