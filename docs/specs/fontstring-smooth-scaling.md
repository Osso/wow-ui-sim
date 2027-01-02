# FontString line height and smooth scaling

Line height follows clean-room answer 211 (Mists and Retail VERIFIED unless marked). `px` = screen pixels per UI unit, with the effective scale; `h` = font height; `t` = text scale. `GetSmoothScaling` / `SetSmoothScaling` and XML `smoothScaling` exist in Retail 12.0.5+ here.

## What it must do

- [x] By default, a line is the face height `P = floor(h * t * px + 0.5)` pixels, 2 to 256. N lines are `N * P + (N - 1) * S` pixels, with `S = floor(spacing * px + 0.99995)`. The limits of the FontString height use these values. `spacing` is not scaled by `t`. With `maxLines` > 0 the permitted height is `maxLines * (P + e * ceil(spacing * H / 768))` pixels (**VERIFIED** Mists and Retail, clean-room answer 213; **INFERRED** for the other clients).
- [ ] `GetNumLines` counts the lines of the full text at the width, without the height and `maxLines`. With `maxLines` > 0 and an explicit width, `GetStringHeight` counts up to `maxLines` lines and ignores the region height (**VERIFIED** Mists and Retail, answer 216; **INFERRED** for the other clients).
- [ ] With pixel rounding off, the string height and the automatic region height use the line height `h`, not `h * t`; the fit test uses `h * t` (**VERIFIED** Mists and Retail, answers 211 and 216; **INFERRED** for the other clients).
- [ ] `SetTextToFit(text)` is `SetText(text)` and `SetWidth(0)`. It stores no height, so the region takes the automatic string height, and an explicit height stays (**VERIFIED** Mists and Retail, answer 216; **INFERRED** for the other clients).
- [ ] Only a FontString has the native `SetTextToFit` (**VERIFIED** Mists, Retail, Forever and PTR, answer 277 (e); **INFERRED** Wrath, Era and Anniversary). Stock buttons that call it get a Lua method from `UIButtonFitToTextBehaviorMixin`.
- [ ] XML `smoothScaling` of a FontString or its virtual template calls the setter in every profile, also where Lua has no `SetSmoothScaling`; `<FontHeight>` keeps pixel mode (**VERIFIED** Mists and Retail, answer 213; **INFERRED** for the other clients).
- [ ] The baseline is `floor(P * ascender / (ascender + |descender|) + 0.5)` pixels below the line top, from the face values of the font file, without a line gap. `OUTLINE` moves the drawn glyphs 1 pixel down, `THICKOUTLINE` 2 (**VERIFIED** Mists and Retail, answer 213; **INFERRED** for the other clients, and for the unrounded share in exact mode).
- [ ] A multiline EditBox that takes its height from its text has the string height plus the top and bottom text insets. A newline at the end adds one line height without spacing; an empty string takes one line height (**VERIFIED** Mists and Retail, answer 213; **INFERRED** for the other clients). The string wraps at the width in which it is drawn. The height follows `SetFont`, `SetFontObject`, a change of the linked Font object and a change of the screen.
- [ ] A change of its linked Font object reaches an EditBox, but not for a property that a setter of the EditBox set after the link (**INFERRED** from the rule for FontStrings, all clients).
- [ ] A native MessageFrame places its messages on a grid of slots, without text scale. The slot pitch is the font height plus the spacing, each rounded up to a pixel; the frame holds `floor(height / pitch)` slots, counting a slot that ends exactly at the edge; a message takes `floor(message height / line height + 0.5)` slots (**VERIFIED** Mists and Retail, answer 213; **INFERRED** for the other clients; that the message is anchored at the outer edge of its slots is **INFERRED**). ScrollingMessageFrame is not native and keeps its Lua or stacked layout.
- [ ] Each SimpleHTML block is its string height plus one spacing of its style, rounded up to a pixel without the frame scale (**VERIFIED** Mists and Retail, answer 213; **INFERRED** for the other clients).
- [ ] Text starts on whole screen pixels, once per text: the top of the block after `justifyV` goes down to a pixel, and the left, center or right goes left to one. Each line adds its own offset (0, minus half its width, minus its width) to the nearest pixel, half away from zero. The later lines follow in whole-pixel steps (**VERIFIED** Mists and Retail, answer 286 d; **INFERRED** for the other clients). Each glyph starts on a whole pixel (**INFERRED**).
- [ ] The shadow is drawn `floor(x)` right and `floor(y)` up from the drawn text, in screen pixels, with the numbers of `SetShadowOffset`. No scale applies and there is no minimum. (0, 0) draws no shadow (**VERIFIED** Mists and Retail, answer 289; **INFERRED** for the other clients).
- [ ] The shadow is drawn first, then the black outline, then the letters (**VERIFIED** Retail, answer 725; **INFERRED** for the other clients).
- [ ] After `SetSmoothScaling(true)` the origin, the line height and the line offset are not rounded, at any screen size (**VERIFIED** Mists and Retail, answer 286 d).
- [ ] A changed `SetTextHeight` value does not stop the drawn rounding, and `SetSmoothScaling(false)` starts it again: the origin is on whole pixels (**VERIFIED** Mists and Retail, answer 289), and a drawn line is `h * t` to the nearest pixel (**VERIFIED** Mists and Retail, answer 211). The line offset is rounded too (**VERIFIED** Mists, **INFERRED** Retail). All **INFERRED** for the other clients.
- [ ] A value within 1/256 pixel of a whole pixel is that pixel. Our choice against rounding errors; native **UNKNOWN**.
- [ ] The left and right cut of the text moves with the text to whole pixels (our choice).
- [x] `GetLineHeight` returns `P` in UI units, without spacing. Tooltips, message frames, edit boxes and SimpleHTML use the same line.
- [x] The rectangle of a FontString or SimpleHTML block cuts its text at the left and right only, so accents and descenders outside a line show. With `maxLines` 0, lines beyond those that fit in the height are not drawn; see the next line for `maxLines`. ScrollFrame and `SetClipsChildren` ancestors also clip vertically. INFERRED: native clips the same way.
- [ ] With `maxLines` > 0, line n is laid out only if `(n - 1) * (P + S)` is less than the FontString height, also a height from two anchors. Such a line is complete. A line lost to the height gets no "..." and `IsTruncated` does not see it. `justifyV` places the block of laid out lines: it leaves a lower rectangle below with TOP, above and below with MIDDLE, above with BOTTOM (**VERIFIED** Mists and Retail, clean-room answer 214; **INFERRED** for the other clients).
- [x] A changed `SetTextHeight` value and `SetSmoothScaling(true)` (also from XML) make the measured line `h * t`, not rounded, for good. An unchanged `SetTextHeight` value, `SetSmoothScaling(false)` and `SetFont` do not change this. `GetLineHeight` then returns `h`.
- [ ] A changed `SetSmoothScaling` value only draws the text again: the stored height and the rectangle stay until the next measurement (**VERIFIED** Mists and Retail, answer 288). An unchanged value does nothing.
- [x] `GetSmoothScaling` returns the last `SetSmoothScaling` / XML value, initially false. It is a flag apart from pixel mode: `SetTextHeight` and Font objects do not change it, and `SetSmoothScaling(true)` also turns pixel mode off (**VERIFIED** Mists and Retail, answer 214; **INFERRED** for the other clients).
- [x] Round-trip per FontString, one getter result, no setter results. Reject missing, nil and nonboolean input before mutation. Secret booleans require an untainted caller.
- [x] Keep `FontStringScaleAnimationMode` independent.

## Known gaps

- The caret and the selection of an EditBox do not follow the rounded origin of its text; the difference is under 1 pixel.
- EditBox cursor lines use the drawn pitch `P + S`. Other native EditBox line arithmetic uses the unrounded `h + s` (**VERIFIED** Mists and Retail, answer 213); that the cursor uses it is **INFERRED**. The difference is under 1 pixel per line.
- `SetSmoothScaling` and XML `smoothScaling` are absent before 12.0.5; native has the flag in Mists too.

## Implementation inventory

- `crates/sim-render/src/font.rs` — `LineRule` and `line_metrics`, the one line formula.
- `crates/sim-gui/src/render/glyph/pixel_grid.rs` — the origin of the text on the pixels of the picture.
- `crates/sim-base/src/widget/font_properties.rs` — the rule of a frame and the exact-line-height flag.
- `src/lua_api/frame/methods/text_attribute_event/` — Lua methods and measurement.
- `crates/sim-gui/src/iced_app/` — drawing, at the rule of the atlas screen.

## Tests asserting this spec

- `tests/fontstring_line_height.rs` — fit table at five screen heights, `SetTextHeight`.
- `tests/fontstring_smooth_scaling.rs` — public API, errors, secrets, XML, the flag.
- `crates/sim-gui/src/iced_app/quad_builders_tests.rs` — drawn line distance and cached measurement.
- `crates/sim-gui/src/render/glyph/pixel_grid_tests.rs` — the origin of the text on whole pixels.
- `tests/fontstring_max_lines.rs` — permitted lines, descenders, ancestor clipping.

## Out of scope

Bitmap strikes, outline padding at the 256 limit, `SetRoundLayoutToNearestPixel`, glyph pixel parity, vendor changes.
