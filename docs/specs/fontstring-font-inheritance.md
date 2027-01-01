# FontString font inheritance

A FontString keeps the properties that a script set on it when its linked Font changes.

## What it must do

- [x] VERIFIED (Retail 70688, Forever 70707): each setter makes its own property explicit: `SetFont`, `SetJustifyH`, `SetJustifyV`, `SetTextColor`, `SetSpacing`, `SetIndentedWordWrap`. `SetShadowColor` and `SetShadowOffset` share one property group.
- [x] VERIFIED: `SetFontObject(font)` and later changes of that Font update only properties that are not explicit.
- [x] VERIFIED: `SetFontObject(nil)` removes the link and keeps values and explicit properties. `GetFontObject` then returns nil.
- [ ] VERIFIED: `SetIndentedWordWrap` converts its argument. INFERRED: the conversion follows Lua, so nil and `false` disable it and other values enable it. UNKNOWN: the result for `0`.
- [x] VERIFIED (clean room answer 529: Retail, Mists, Forever; UNKNOWN: the other clients, which use the same rule): a FontString has one color. `SetTextColor` and `SetVertexColor` write it, `GetTextColor` and `GetVertexColor` read it, and the last call wins. A call without an alpha keeps the old alpha; an explicit 0 counts. A FontString without a color is white with alpha 1. On Wrath, `SetTextColor` without an alpha sets 1 ([T8](wrath-region-text-contracts.md)). INFERRED: `SetVertexColor` makes the color explicit, as `SetTextColor` does.
- [ ] INFERRED: justification, height and colour from XML are explicit. No test covers this rule.

## How it works

- `crates/sim-base/src/widget/font_properties.rs` — the set of property groups.
- `src/lua_api/frame/methods/button_anchor_hierarchy/font_strings.rs` — links, unlinks and applies Font values.
- `crates/sim-frames/src/lua_api/globals/font_strings_collection/fonts.rs` — Font setters pass their property group to linked FontStrings.

## Tests asserting this spec

- `tests/fontstring_font_inheritance.rs`
- `tests/text_base_color.rs` — one color for both setters.
- `crates/sim-gui/src/iced_app/issue89_render_tests.rs` — right-aligned pixels after `SetFontObject`.

## Out of scope

- UNKNOWN: whether `SetFontHeight` and `SetTextHeight` make the font explicit natively. In the simulator they do not, so a new Font replaces the height.
- UNKNOWN: the native alternate renderer path of a non-nil `SetFontObject`.
- Widgets other than FontString keep their earlier behaviour. The evidence covers FontString only.
- A Font linked to another Font does not pass on later changes of the other Font.
