# XML fonts and font strings

## What it must do

### Height of a `<Font>`

- [ ] A `<Font>` takes its height from its `<FontHeight>` child, as `<AbsValue val>` or `val`, else from its `height` attribute. This also applies to the roman member of a `<FontFamily>`.
- [ ] A font that inherits without a height of its own has the height of its parent. Its own height replaces that value.
- [ ] Wrath: every font object of the stock `FrameXML/Fonts.xml` has the height that the file names, and the fonts of `FontStyles.xml` have the height of their chain. Only the Wrath client uses the `<FontHeight>` child in a `<Font>`.

### Outline and monochrome

- [ ] XML `outline="NORMAL"` gives the flag `OUTLINE`, `outline="THICK"` gives `THICKOUTLINE`, `NONE` gives none, and `monochrome="true"` gives `MONOCHROME`. This applies to `<Font>`, the roman member of a `<FontFamily>`, `<FontString>` and virtual FontString templates. **VERIFIED**: `NORMAL` and `THICK` occur in the stock XML of all seven clients, `monochrome="true"` in that of Wrath, Mists, Era and Anniversary. **INFERRED**: the flag that each value gives; no clean-room answer states it. No stock XML uses `outline="NONE"`.
- [ ] `GetFont` of the Font object and of a FontString returns these flags, and the FontString draws the outline that they name.
- [ ] `OUTLINE` draws black copies of the text 1 pixel away in eight directions. `THICKOUTLINE` draws these and the copies 2 pixels away, so no gap shows beside a thin stroke. **VERIFIED** (Mists and Retail, answer 213): an outlined glyph cell is 2 or 4 pixels larger. **INFERRED**: 2 belongs to `OUTLINE` and 4 to `THICKOUTLINE` (answer 214), so the outline is 1 or 2 pixels wide on each side. The copies in eight directions are how the simulator draws it; the native drawing method is **UNKNOWN**.
- [ ] An element without `outline` and `monochrome` keeps the inherited flags. An element with one of them replaces all inherited flags: an absent one is off. **UNKNOWN** natively; no stock font sets only one of them over an inherited other.
- [ ] Monochrome text is not drawn: the renderer has no rasterizer without antialiasing. The flag is only in `GetFont`.

### Wrapping

- [ ] A FontString has the `wordwrap` and `maxLines` of its virtual templates, at XML creation and with `CreateFontString(name, layer, template)`. Its own XML attribute replaces the template value.
- [ ] Stock templates whose visible text this changes: `QuickJoinButtonMemberTemplate` and `QuickJoinButtonQueueTemplate` (`maxLines="1"`; retail, PTR, wowforever); `LFGBrowseSearchEntryTooltipActivityNameTemplate` and `LFGBrowseSearchEntryTooltipCompletedEncounterTemplate` (`wordwrap="false"`; wowforever, Era, Anniversary, and Mists if it loads the LoadOnDemand addon; the PTR files are gated to `classic, camelot`). Wrath has no such template.

## How it works

- `crates/sim-xml/src/types_fonts.rs` — `FontXml::xml_height`, the XML names of the font flags.
- `src/lua_api/frame/methods/button_anchor_hierarchy/font_strings.rs` — applies virtual FontString templates.
- `src/loader/xml_fontstring.rs` — applies the attributes of one XML FontString.
- `src/loader/xml_file.rs` — creates the font objects. A stock object replaces the values of a preseeded object with the same name (`crates/sim-frames/src/lua_api/globals/font_strings_collection/standard_fonts.rs`).

## Tests asserting this spec

- `src/loader/tests/xml_text_region_defaults.rs`
- `tests/wrath_text_fonts.rs` (Wrath)

## Out of scope

- `RelValue` heights: no stock client uses them.
