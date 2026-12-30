# Socket lines of an item tooltip

Each socket of an item has a line of type 3 (`GemSocket`) after the stats and resistances and before the effects. Evidence: clean room answer 388, VERIFIED for Retail 70688, Forever 70707 and Mists 70631. PTR, Wrath, Era and Anniversary are INFERRED; the last three follow Mists.

## What it must do

- [ ] The sockets are the three types of the [item row](item-num-sockets.md) with the gems of the item link. Rows that the host supplied for an owned item win over them.
- [ ] Empty socket: `leftText` is the global string `EMPTY_SOCKET_<TYPE>`, the color is `DISABLED_FONT_COLOR`, and `socketType` has the type. The field, not the text, changes some types: Cypher and Primordial give Meta, Tinker gives PunchcardRed, SingingThunder gives Yellow, SingingSea gives Blue, SingingWind gives Red, Fiber gives Hydraulic.
- [ ] Without the global string, Retail, PTR and Forever keep the line with the text "". Mists and the older clients have no line.
- [ ] Socket with a gem: `gemIcon`, `gemItemID` and `NORMAL_FONT_COLOR`, no `socketType`. It never shows as an empty socket.
- [ ] Mists, Wrath, Era and Anniversary draw the picture without the stock UI: the gem icon, or `UI-EmptySocket-<TYPE>`. It takes the next of the ten textures `<tooltip>Texture1` to `10`, stands left of the text of its row and moves that text to the right. There is no picture in the first row or after ten. The other clients draw it in `TooltipDataRules.lua`.
- [ ] INFERRED: when the rows go, the pictures hide and the moved text goes back.

## Known gaps

- The text of a gem line is "". The client shows the enchantment of the gem in a color code, then its condition. The simulator has no gem enchantments with amounts.
- The socket bonus line, and sockets that an enchantment or a bonus added.
- Wrath: a gem field with an unknown enchantment ID reads as an empty socket ([item-attachments](item-attachments.md)).
- Mists: the picture on the row before when the global string is missing. Place and size of the picture are those of `AddTexture` (`template_textures.rs`, clean room answer 337; Era and Anniversary INFERRED).

## Implementation

- `src/c_api/socket_types.rs`, `src/lua_api/globals/missing_surface/tooltip_info/socket_lines.rs`, `src/lua_api/frame/methods/widgets/tooltip/row_textures.rs` (Wrath) and `template_textures.rs` (Mists, Era, Anniversary).

## Tests

- `tests/item_socket_lines.rs`, `tests/tooltip_verified_lane.rs`.
