# FontString text scale

`SetTextScale` scales the text of a FontString. It does not scale the frame or its rectangle width.

## What it must do

- [ ] Glyphs and inline icons draw at the text scale. The native font height is the logical height times the text scale (**VERIFIED** Retail and Forever, clean-room answer 47; **INFERRED** for the other clients). Line spacing does not: see [line height](fontstring-smooth-scaling.md) (answer 213).
- [ ] Text wraps at the FontString width: a larger text scale gives more lines. `GetStringHeight`, `GetNumLines` and `IsTruncated` agree with the drawing (**INFERRED**). The width at scale 2 is not exactly twice the width at scale 1, because [letter steps](fontstring-letter-steps.md) are whole pixels.
- [ ] `SetFont`, `SetFontHeight` and `SetTextScale` measure an auto-size FontString again, so its stored width and height follow (**VERIFIED** Retail and Forever, clean-room items 45 and 47; **INFERRED** PTR, Mists, Era, Anniversary and Wrath).
- [ ] A scale that is not above 2^-23, or that differs from the current scale by less than 2^-22, does nothing (**VERIFIED** Mists, answer 201; **INFERRED** for the other clients).
- [ ] The indent of indented word wrap stays 15 screen pixels.
- [ ] The shadow offset does not change with the text scale (**VERIFIED** Mists and Retail, answer 289; [rule](fontstring-smooth-scaling.md)).

## Tests asserting this spec

- `tests/fontstring_text_scale.rs`: wrapped lines, height and the stored size.
- `crates/sim-gui/src/iced_app/quad_builders_tests.rs`: drawn glyphs.
- `tests/inline_icon_width.rs`, `tests/spacing_roundtrip.rs`: icons and spacing.
