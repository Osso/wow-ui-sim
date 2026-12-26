# FontString letter steps and natural width

The step is the distance from one letter to the next. The steps decide `GetStringWidth`, the `GetWidth` of a FontString without a width, the line breaks, the drawn letters and the caret.

Rules are **VERIFIED** for Mists and Retail (clean-room answers 214, 289 and 291) and **INFERRED** for the other clients, unless marked. `P` = whole pixels of the face, `upem` = font units per em ([line height](fontstring-smooth-scaling.md)).

## What it must do

- [ ] The advance of a letter is `A = trunc(advance in pixels) + 1`, with the advance in 1/64 pixel. A whole advance of 7 pixels is thus 8. `THICKOUTLINE` adds 1 more, `OUTLINE` nothing.
- [ ] Only negative pairs of the `kern` table count: `K = A - floor(-kerning in pixels)`. A positive pair does nothing.
- [ ] Text in a size that is not the face size (after `SetTextHeight` or with smooth scaling) has the step `K * drawn size / P`. Drawing rounds each step to the nearest pixel; measuring does not.
- [ ] The last letter of a line takes `bitmap width + ceil(left bearing)`, and 2 pixels more with `OUTLINE`, 4 with `THICKOUTLINE`. The same 2 or 4 pixels stand before the first letter of a measured text.
- [ ] A line wraps only when it is wider than its region. The region is rounded up to a whole pixel of the face. The space at the break does not count.
- [ ] A letter before an inline icon has the width of a last letter, and no pair crosses the icon. Drawing starts the text after an icon on a whole pixel; measuring and wrapping do not round it. A color code changes nothing.
- [ ] A change of the effective scale or of the screen size measures the text again, because the steps are whole screen pixels.
- [ ] INFERRED: a space at the end keeps its step, and a wrapped line that is not the last one is as wide as the sum of its steps.
- [ ] INFERRED: centre and right justification use the same line width.
- [ ] Glyphs are drawn without hinting (answer 213) and without ligatures (**INFERRED**: one glyph for each letter).

## How it works

`src/render/letter_steps.rs` holds the one function that shapes text, `WowFontSystem::shape_text`. It gives cosmic-text the difference between the native step and the font advance as the letter spacing of each letter. Measuring, drawing, wrapping and the caret read its lines. Text in pieces passes the first letter of the next piece as `after`.

## Tests asserting this spec

- `src/render/letter_steps_tests.rs`, with the font `tests/fixtures/overhang_font/kern.ttf`: steps, pairs, end widths, outlines, wrap limit and letter starts.
- `tests/fontstring_natural_width.rs`: the width that Lua reads.
- `tests/inline_icon_width.rs`: icons in measured text, and a wide icon wraps it.
- `crates/sim-gui/src/iced_app/issue89_render_tests.rs`: the overhanging pixels stay visible.

## Known gaps

- `GetStringWidth` measures the first line; native returns the widest one (answer 214).
- A letter that the font file does not have keeps the advance of the font that draws it.
- The bearing of a font that is opened with the `FILTER` flag, and fixed-width text, are not modelled.
- A justified line with inline icons counts the space at its break.
- UNKNOWN: whether the face keeps its old `P` after a changed `SetTextHeight`. The simulator uses the new height.
- UNKNOWN: whether the client cuts glyph ink at the FontString rect. The simulator cuts it.
