# XML fonts and font strings

## What it must do

### Height of a `<Font>`

- [ ] A `<Font>` takes its height from its `<FontHeight>` child, as `<AbsValue val>` or `val`, else from its `height` attribute. This also applies to the roman member of a `<FontFamily>`.
- [ ] A font that inherits without a height of its own has the height of its parent. Its own height replaces that value.
- [ ] Wrath: every font object of the stock `FrameXML/Fonts.xml` has the height that the file names, and the fonts of `FontStyles.xml` have the height of their chain. Only the Wrath client uses the `<FontHeight>` child in a `<Font>`.

## How it works

- `crates/sim-xml/src/types_fonts.rs` — `FontXml::xml_height`.
- `src/loader/xml_file.rs` — creates the font objects. A stock object replaces the values of a preseeded object with the same name (`src/lua_api/globals/font_strings_collection/standard_fonts.rs`).

## Tests asserting this spec

- `src/loader/tests/xml_text_region_defaults.rs`
- `tests/wrath_text_fonts.rs` (Wrath)

## Out of scope

- `RelValue` heights: no stock client uses them.
