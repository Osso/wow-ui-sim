# Colour markup

`|cAARRGGBB`, `|cnNAME:`, `|cnIQ<n>:` and `|r` in tooltip lines and FontStrings. "Answer 178" is clean-room evidence for Retail 70688 and Mists 70631.

## What it must do

- [ ] VERIFIED (answer 178): `|cnNAME:` names a GlobalColor row of the client, case-sensitive. A Lua global, changed or new, has no effect. INFERRED for PTR, Era, Anniversary and Forever.
- [ ] VERIFIED (answer 178): a name without a row rejects the escape, which shows as text from `|c`; no replacement colour. INFERRED: a following `|r` still closes the enclosing colour.
- [ ] VERIFIED (answer 178): `|cnIQ<n>:` reads what `GetItemQualityColor` reads: the override store first (quality 8 reads override 7), then the quality row.
- [ ] VERIFIED (answer 178): the number is the decimal prefix of a nonempty suffix, and its low byte must be at most 8. `IQ4x` is 4; `IQ`, `IQ9` and `IQ-1` are rejected. INFERRED: `IQx` and `IQ256` are 0.
- [ ] The colour is resolved when glyphs are built. An override change does not mark text dirty: shown tooltip lines keep the colour they were built with, and other text takes the new colour when its quads are next rebuilt. UNKNOWN whether native updates shown text.
- [ ] `GetText` returns the markup.
- [ ] INFERRED (question 334 is open): an escape colors only the glyphs after it, also at the start of the text. `GetTextColor` of a FontString, button text or EditBox stays, and text after `|r` and the next plain text have that color.
- [ ] INFERRED (question 334 is open): an EditBox paints the escapes of its text.
- [ ] INFERRED (question 334 is open), all clients: `AddLine`, `AddDoubleLine` and `GameTooltip:SetText` color the escapes of their text. On Mists, Era, Anniversary, Wrath and Forever the color segments of matching `processingInfo` data win for the first two.
- [ ] UNKNOWN (Wrath 3.3.5a, no evidence for `|cn`): the simulator keeps its behaviour. FontStrings drop the escape and give no colour; tooltip lines take the constant that `Constants.lua` defines.

## Implementation inventory

- `crates/sim-render/src/wow_markup.rs` — the one reader of the colour escapes, the quality number rule and the glyph-build colour.
- `crates/sim-data-profile/src/global_color_rows.rs` — the rows of the selected client and the quality row names.
- `src/lua_api/frame/methods/widgets/tooltip/text_markup.rs` — tooltip line segments.
- `src/lua_api/frame/methods/text_attribute_event/text/update.rs` — stores text without a change of the color.
- `src/render/glyph/text_emit.rs` — glyph colors of FontStrings, buttons and EditBoxes.
- `src/c_api/c_color_overrides.rs` — copies the override words to `WidgetRegistry` for the glyph build.

## Tests asserting this spec

- `tests/colour_markup.rs`, `tests/color_globals.rs`, `tests/text_base_color.rs`.
- `crates/sim-gui/src/iced_app/issue89_render_tests.rs`: `a_leading_color_escape_paints_only_its_own_letters`.

## Known gaps

- On Forever, a colour catalog that the host supplies reaches tooltip lines only; FontString glyphs read the committed rows.

## Out of scope

- Native behaviour of a malformed `|c` hex word: the escape is removed and gives the enclosing line colour.
