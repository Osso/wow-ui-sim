# Socket lines of an item tooltip

Each socket of an item has a line of type 3 (`GemSocket`) after the stats and resistances and before the effects. Evidence: clean room answer 388, VERIFIED for Retail 70688, Forever 70707 and Mists 70631; the texts and the bonus line are from answer 550. PTR, Wrath, Era and Anniversary are INFERRED; the last three follow Mists.

## What it must do

- [ ] The sockets are the three types of the [item row](item-num-sockets.md) with the gems of the item link. Rows that the host supplied for an owned item win over them.
- [ ] Empty socket: `leftText` is the global string `EMPTY_SOCKET_<TYPE>`, the color is `DISABLED_FONT_COLOR`, and `socketType` has the type. The field, not the text, changes some types: Cypher and Primordial give Meta, Tinker gives PunchcardRed, SingingThunder gives Yellow, SingingSea gives Blue, SingingWind gives Red, Fiber gives Hydraulic.
- [ ] Without the global string, Retail, PTR and Forever keep the line with the text "". Mists and the older clients have no line.
- [ ] Socket with a gem: `gemIcon`, `gemItemID` and `NORMAL_FONT_COLOR`, no `socketType`. It never shows as an empty socket.
- [ ] The text of a gem line is the enchantment of the gem in the color code of `HIGHLIGHT_FONT_COLOR`. INFERRED: the text is the name in `SpellItemEnchantment`.
- [ ] An amount is the factor of the enchantment times its curve at a level, rounded, and at least 1. The level is not above the `MaxLevel` of the enchantment (without one 123, on Mists 100), and below the lowest level (25, or 1 with the flag `0x20`) it is that one. Without a scaling class the stored amount shows. INFERRED: the level is the one of the player.
- [ ] A meta gem with conditions has a row for each one after its text: a line break, two spaces and `ENCHANT_CONDITION_REQUIRES` with the comparison. A met condition is `HIGHLIGHT_FONT_COLOR`, another one `DISABLED_FONT_COLOR`. With an unmet condition the text of the gem is `DISABLED_FONT_COLOR` too. INFERRED: the worn gems count, and each stored clause shows.
- [ ] An item with sockets and a bonus has the line `ITEM_SOCKET_BONUS` after its sockets, without wrap. It is `FRIENDLY_STATUS_COLOR` when each socket has a gem with a color of the socket, else `DISABLED_FONT_COLOR`, which gives it the type `DisabledLine` on Retail and PTR. Conditions of meta gems do not count.
- [ ] Mists, Wrath, Era and Anniversary draw the picture without the stock UI: the gem icon, or `UI-EmptySocket-<TYPE>`. It takes the next of the ten textures `<tooltip>Texture1` to `10`, stands left of the text of its row and moves that text to the right. There is no picture in the first row or after ten. The other clients draw it in `TooltipDataRules.lua`.
- [ ] INFERRED: when the rows go, the pictures hide and the moved text goes back.

## Known gaps

- Retail: a second test of the filled sockets can make the bonus inactive; its rule is UNKNOWN (answer 550, 3). No text is `ERROR_COLOR` for a missing skill or level.
- The line of a gem whose amount depends on the player has the text "" (`data/socket_texts/provenance.json` has the enchantments). An item with such a bonus has no bonus line.
- Sockets that an enchantment or a bonus added.
- Wrath: a gem field with an unknown enchantment ID reads as an empty socket ([item-attachments](item-attachments.md)).
- Mists: the picture on the row before when the global string is missing. Place and size of the picture are those of `AddTexture` (`template_textures.rs`, clean room answer 337; Era and Anniversary INFERRED).

## Implementation

- `src/socket_texts.rs`, `tools/gen_socket_texts.py`, `src/c_api/socket_types.rs`, `src/lua_api/globals/missing_surface/tooltip_info/socket_lines.rs`, `src/lua_api/frame/methods/widgets/tooltip/row_textures.rs` (Wrath) and `template_textures.rs` (Mists, Era, Anniversary).

## Tests

- `tools/test_gen_socket_texts.py`, `tests/item_socket_lines.rs`, `tests/tooltip_verified_lane.rs`.
