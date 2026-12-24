# FontString text scale

`SetTextScale` scales the text of a FontString. It does not scale the frame or its rectangle width.

## What it must do

- [ ] Glyphs, line spacing and inline icons draw at the text scale. The native font height is the logical height times the text scale (**VERIFIED** Retail and Forever, clean-room answer 47; **INFERRED** for the other clients).
- [ ] Text wraps at the FontString width: a larger text scale gives more lines. `GetStringHeight`, `GetNumLines` and `IsTruncated` agree with the drawing (**INFERRED**; native wrap points are **UNKNOWN**).
- [ ] Retail and Forever: the auto height follows a change of the text scale.
- [ ] The indent of indented word wrap stays 15 screen pixels.
- [ ] The shadow offset does not change with the text scale (**UNKNOWN** natively).

## Not covered

- [ ] Builds without `retail-12-1-5` do not remeasure the stored auto extent after a font, font height or text scale change, so wrapped scaled text can be cut off at the old height.

## Tests asserting this spec

- `tests/fontstring_text_scale.rs`: wrapped lines and height.
- `crates/sim-gui/src/iced_app/quad_builders_tests.rs`: drawn glyphs.
- `tests/inline_icon_width.rs`, `tests/spacing_roundtrip.rs`: icons and spacing.
