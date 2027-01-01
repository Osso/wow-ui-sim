# Font list, font information and text size

## What it must do

- [ ] `GetFonts()` gives the names of the Font objects. The simulator sorts them; UNVERIFIED: the native order.
- [ ] `GetFontInfo(font)` takes a Font object or its name and gives the fields of `FontScriptInfo` (VERIFIED: stock `FontDocumentation.lua`): `color`, `height`, `outline`, `shadow` or nil, `fontObject`, `canBeUserScaled`. An unknown font gives nil.
- [ ] `canBeUserScaled` is the XML attribute of the `<Font>` element (VERIFIED: `UI.xsd`, default false). INFERRED: a font that inherits from such a font does not get it.
- [ ] The text size setting of the player (`userFontScale`) changes the text of these fonts through stock `TextSizeManager.lua`.

## Implementation inventory

- `crates/sim-frames/src/lua_api/globals/font_strings_collection/fonts.rs`, `src/loader/xml_file.rs`, `crates/sim-xml/src/types_fonts.rs`

## Tests asserting this spec

- `tests/font_api.rs`
- `tests/blizzard_ui/blizzard_accessibilitytemplates/behavior_text_size_manager.rs`
