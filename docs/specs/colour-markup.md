# Colour markup

`|cAARRGGBB`, `|cnNAME:`, `|cnIQ<n>:` and `|r` in tooltip lines and FontStrings. "Answer 178" is clean-room evidence for Retail 70688 and Mists 70631. "Answer 334" is clean-room evidence for Retail 70688, PTR 70668, Forever 70707 and Mists 70631; its rules are INFERRED for Era, Anniversary and Wrath.

## What it must do

- [ ] VERIFIED (answer 178): `|cnNAME:` names a GlobalColor row of the client, case-sensitive. A Lua global, changed or new, has no effect. INFERRED for PTR, Era, Anniversary and Forever.
- [ ] VERIFIED (answer 178): a name without a row rejects the escape, which shows as text from `|c`; no replacement colour. INFERRED: a following `|r` still closes the enclosing colour.
- [ ] VERIFIED (answer 178): `|cnIQ<n>:` reads what `GetItemQualityColor` reads: the override store first (quality 8 reads override 7), then the quality row.
- [ ] VERIFIED (answer 178): the number is the decimal prefix of a nonempty suffix, and its low byte must be at most 8. `IQ4x` is 4; `IQ`, `IQ9` and `IQ-1` are rejected. INFERRED: `IQx` and `IQ256` are 0.
- [ ] The colour is resolved when glyphs are built. An override change does not mark text dirty: shown tooltip lines keep the colour they were built with, and other text takes the new colour when its quads are next rebuilt. UNKNOWN whether native updates shown text.
- [ ] VERIFIED (answer 371; Retail, PTR, Mists, Forever): `|C` reads as `|c`, `|CN` as `|cn` and `|R` as `|r`. Other escapes keep a different meaning in capitals. INFERRED for Era, Anniversary and Wrath.
- [ ] VERIFIED (answer 371; Retail, Mists, Forever): `|c` without eight hexadecimal digits after it starts no colour. INFERRED: its characters are drawn.
- [ ] `GetText` returns the markup, with the [plural words](plural-words.md) chosen.
- [ ] VERIFIED (answer 334): the text of a FontString, a button or a SimpleHTML block never changes its stored color. INFERRED: `GetTextColor` stays, also when the escape covers the full text, and the same is true for an EditBox.
- [ ] VERIFIED (answer 334): the glyphs start with the present text color. `|c` adds a level, `|r` removes one, and `|r` without an open level does nothing. Text after the last `|r` follows a later `SetTextColor`. INFERRED: an escape without `|r` colors the rest of the text, and its letters keep their color after `SetTextColor`.
- [ ] VERIFIED (answer 334): AA needs its two digits but has no effect. The alpha of the text color applies, so `|c00ff0000` is as visible as `|cffff0000` (INFERRED).
- [ ] VERIFIED (answer 334): an icon has the `r:g:b` of its own escape, or white. It takes the alpha of the text color, not its RGB and not the color of an escape.
- [ ] VERIFIED (answer 334): a font object, also the one of a button state, changes the text color only when no explicit color is set. INFERRED: letters in an escape keep their color.
- [ ] VERIFIED (answer 334): an EditBox paints the escapes of its text. When the visible part starts in an open escape, it has the color of that escape.
- [ ] VERIFIED (answer 334) for `AddLine` and `AddDoubleLine`, INFERRED for `GameTooltip:SetText`: the arguments are the color of the row FontString, and the escapes color their letters. On Mists, Era, Anniversary, Wrath and Forever the color segments of matching `processingInfo` data win for the first two.
- [ ] A tooltip paints the text and color of the row FontString, so a later `SetText` or `SetTextColor` changes the picture ([named rows](tooltip-named-rows.md)). INFERRED: a color segment of supplied data that has the color of its row has no color of its own.
- [ ] UNKNOWN (Wrath 3.3.5a, no evidence for `|cn`): the simulator keeps its behaviour. FontStrings drop the escape and give no colour; tooltip lines take the constant that `Constants.lua` defines.

## Implementation inventory

- `crates/sim-render/src/wow_markup.rs` — the one reader of the colour escapes, the quality number rule and the glyph-build colour.
- `crates/sim-data-profile/src/global_color_rows.rs` — the rows of the selected client and the quality row names.
- `src/lua_api/frame/methods/widgets/tooltip/text_markup.rs` — tooltip line segments.
- `crates/sim-frames/src/lua_api/frame/methods/text_attribute_event/text/update.rs` — stores text without a change of the color.
- `crates/sim-gui/src/render/glyph/text_emit.rs` — glyph colors of FontStrings, buttons and EditBoxes.
- `src/c_api/c_color_overrides.rs` — copies the override words to `WidgetRegistry` for the glyph build.

## Tests asserting this spec

- `tests/colour_markup.rs`, `tests/color_globals.rs`, `tests/text_base_color.rs`.
- `crates/sim-gui/src/iced_app/issue89_render_tests.rs`: `a_leading_color_escape_paints_only_its_own_letters`, `an_icon_in_text_takes_only_the_alpha_of_the_text_color`.
- `crates/sim-gui/src/render/glyph/inline_emit.rs`: `the_alpha_of_a_color_escape_has_no_effect`.

## Known gaps

- On Forever, a colour catalog that the host supplies reaches tooltip lines only; FontString glyphs read the committed rows.
