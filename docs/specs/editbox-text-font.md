# EditBox XML text properties

`src/loader/own_text.rs` applies an EditBox's own or nearest inherited `<FontString>` text properties. This is a simulator model; the contributor's Forever client observations are not independent native verification. See [EditBox investigation](../wiki/investigations/editbox-text-font.md).

## What it must do

- [ ] Apply the selected XML text font object, explicit horizontal/vertical justification and color on ordinary XML and runtime template paths.
- [ ] Apply instance text insets or the nearest template's text-inset record on both paths.
- [ ] Keep unverified XML font-source selection and justification precedence behind `optional-tests`.
- [x] On Retail and Forever, `GetFontObject()` returns the EditBox-owned Font. `SetFontObject(source)` links the source without replacing the owned Font. Clean-room item 42: Retail 70688 owned store `0x1438157e1`, source store `0x140520561`; Forever 70707 `0x14385e061` and `0x1405331d1`.

## How it works

- [EditBox investigation](../wiki/investigations/editbox-text-font.md).

## Implementation inventory

- `src/loader/own_text.rs`: selection and application of text properties, also for [message frames](message-frame-inline-colors.md).
- `src/loader/xml_frame/finalize.rs`: ordinary XML application.
- `src/lua_api/globals/create_frame/template_chain/runtime_loader_effects.rs`: runtime font application.
- `src/lua_api/globals/template/direct.rs`: text-inset record selection.
- `src/loader/xml_frame/setup.rs` and `src/lua_api/globals/create_frame/template_chain/runtime.rs`: inset application.
- `crates/sim-base/src/widget/frame.rs`: modeled LEFT default.
- `crates/sim-frames/src/lua_api/frame/methods/text_attribute_event/text/formatting.rs`: EditBox-owned Font and assigned source link.

## Tests asserting this spec

- `tests/editbox_text_defaults.rs`: optional synthetic-template tests for default justification, inherited font source/color, explicit justification/color and inherited left/right insets.
- `tests/font_api.rs`: EditBox Font identity and two successive source links.

## Known gaps (current cycle)

- [ ] Build and run affected tests on the combined merge tree.
- [ ] Verify default LEFT and XML font-source selection/justification rules independently for each affected profile.
- [ ] Verify the contributor's native template values and XML Instructions-region interaction. Current tests do not prove SearchBoxTemplate native parity.

## Out of scope

This change does not model the contributor-reported SearchBoxTemplate/Instructions font replacement or the name/flags of the owned Font. It does not establish partial-property merging, inline font file/size application, native default font/color, vertical justification or alpha parity. Existing master assertions remain unchanged.
