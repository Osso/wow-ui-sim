# Enchantment row of an item tooltip

## What it must do

- [ ] An item with a permanent enchantment has one row of the type `ItemEnchantmentPermanent` (15), after the stats and resistances and before the sockets and the effects.
- [ ] The enchantment is the second field of the item link: of the shown link, or of the link of the bag or worn item. A catalog item has none.
- [ ] Retail, PTR, Forever and Mists: `ENCHANTED_TOOLTIP_LINE` with the text. Wrath, Era and Anniversary: only the text.
- [ ] The text is the name in `SpellItemEnchantment`; its amounts follow the rules of the [gem lines](tooltip-item-sockets.md).
- [ ] The row is green (`FRIENDLY_STATUS_COLOR`).

## Best-guess basis

- VERIFIED on Retail, PTR and Forever (clean room answers 585 and 592): the position, the string and the type.
- VERIFIED on Mists: the position. INFERRED: the string and the type.
- INFERRED: the color, the player level for the amounts, and all rules on Wrath, Era and Anniversary.

## Known gaps

- Retail makes the row red when the player cannot use the enchantment, and has rows for its skill and level (`ENCHANT_ITEM_REQ_SKILL`, `ENCHANT_ITEM_REQ_LEVEL`). They are not here.
- The row of a temporary enchantment (`ITEM_ENCHANT_TIME_LEFT`).
- Retail, PTR and Forever give the rows that they build for a socket enchantment the type 30. Which gems have such rows is UNKNOWN, so the gem line keeps the type 3.
- An enchantment whose amount depends on the player has no row (`data/socket_texts/provenance.json` has the IDs).

## Implementation

- `src/lua_api/globals/missing_surface/tooltip_info/enchantment_line.rs`, `src/socket_texts.rs`, `tools/gen_socket_texts.py`.

## Tests

- `tests/tooltip_item_spell/enchantment_line.rs`, `tools/test_gen_socket_texts.py`.
