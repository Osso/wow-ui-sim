# FontString letter steps and natural width

The step is the distance from one letter to the next. The steps decide `GetStringWidth`, the `GetWidth` of a FontString without a width, the line breaks, the drawn letters and the caret.

Rules are **VERIFIED** for Mists and Retail (clean-room answers 214, 288, 289, 291 and 304) and **INFERRED** for the other clients, unless marked. A rule from answer 444 or 471 is **VERIFIED** only for the clients that it names (Retail, Forever, Mists) and **INFERRED** for PTR, Wrath, Era and Anniversary. `P` = whole pixels of the face, `upem` = font units per em ([line height](fontstring-smooth-scaling.md)).

## What it must do

- [ ] The advance of a letter is `A = trunc(advance in pixels) + 1`, with the advance in 1/64 pixel. A whole advance of 7 pixels is thus 8. `THICKOUTLINE` adds 1 more, `OUTLINE` nothing.
- [ ] Only negative pairs of the `kern` table count: `K = A - floor(-kerning in pixels)`. A positive pair does nothing.
- [ ] A changed `SetTextHeight` value keeps the loaded face and its `P`; an equal value does nothing (answer 288). `SetFont`, `SetFontObject` and (**INFERRED**) `SetFontHeight` load a face again, also at the height that the text already has.
- [ ] Text in a size that is not the face size (after `SetTextHeight` or with smooth scaling) has the step `K * drawn size / P`. Drawing rounds each step to the nearest pixel; measuring multiplies the whole sum, with the outline and the end width, by `drawn size / P` once.
- [ ] The last letter of a line takes `bitmap width + ceil(left bearing)`, and 2 pixels more with `OUTLINE`, 4 with `THICKOUTLINE`. The same 2 or 4 pixels stand before the first letter of a measured text. The bitmap and the bearing come from the outline in 1/64 pixel, scaled as FreeType does it: a 16.16 scale and one rounding (`W` of Morpheus at 45 pixels is 50 wide, not 51).
- [ ] The shadow takes room before a line (answer 444, **VERIFIED** Retail, Forever, Mists): `ceil(x)` face pixels for a positive `x` of `SetShadowOffset`, else 0. `y`, the color and the alpha do not matter. It stands beside the outline room: in a measured text only before the first explicit line, in a wrapped or shortened text before every line. The letters are drawn where they were.
- [ ] `SetShadowOffset` with a changed value measures the text again; the same value does nothing.
- [ ] `GetWrappedWidth` measures each wrapped line alone and gives the widest (answer 444). A line has the spaces at its end, and its last letter has the step to the next line, so the result can be wider than the region (answer 471, **VERIFIED** Retail, Forever, Mists by static reading). This holds for plain text, also before a word that is itself broken, and for text with icons; a tooltip row that wraps takes the same width on Retail, PTR and Forever. Text on one line gives exactly the width of the full text, `GetStringWidth` of text that is not cut. The region is the explicit width, else the width from anchors. Drawing, alignment and the caret use the drawn width, without these spaces. Without a font system it is the smaller of the text width and the region width.
- [ ] `GetStringWidth` is the width of the widest explicit line. Each later line also has the step from the last letter before it to its first letter, and only the first line has the room of the outline before it. Drawing and wrapping do not add this step. **INFERRED**: an empty line keeps the letter before it, and no step crosses an icon.
- [ ] With word wrap off `GetNumLines` and `GetWrappedWidth` break the full text by letters: a line ends before the first letter that does not fit, also inside a word, and keeps the spaces there (answer 471, **VERIFIED** Retail, Forever, Mists). An icon counts like a letter. The drawn text stays on one line. A region narrower than the first letter breaks nothing, so the result is the whole line (**INFERRED**, answer 471; text without icons only).
- [ ] A word wider than its region starts on a line of its own and breaks between its letters, in plain text and in text with inline icons, for measuring and for drawing. The line ends at its last break point, or without one at the letter that does not fit (**VERIFIED** Mists and Retail, answer 203; text with icons **INFERRED** from the one line breaker of answer 471). Without non-space wrap the drawn text is cut there ([rectangle queries](rectangle-geometry-queries.md)).
- [ ] `GetStringWidth` and `GetTextWidth` measure the "..." copy when the FontString has an explicit width and an explicit height or max lines, and the text does not fit them. A size from anchors never cuts it here, but it does cut the drawn text. The copy is measured on its explicit lines, so a copy of two wrapped lines is wider than the region. `GetUnboundedStringWidth` and `GetWrappedWidth` always measure the full text (answer 471, **VERIFIED** Retail, Forever, Mists).
- [ ] `GetStringWidth` and `GetTextWidth` keep the measured width, in screen pixels, until the same clears as the [stored height](rectangle-geometry-queries.md). So another shadow `x` of the Font object shows only after the next measurement (answer 288, **VERIFIED** Mists, **INFERRED** the other clients).
- [ ] A line wraps only when it is wider than its region. The region is rounded up to a whole pixel of the face. The space at the break does not count for this test, also before a word that is itself broken, and in text with icons. A tooltip row with colors breaks at the same places, also when Lua gives it to another parent: its colors are color changes in one text, also in a row with icons.
- [ ] A line breaks after a space, and after the last one of several spaces (those before it stay on the line), after `;` and `/`, and after `-` but not before `,` or `-`. It does not break at U+00A0. **VERIFIED** on Mists (answer 291), **INFERRED** for the other clients. Next to an East Asian letter and after other white space the Unicode line rules decide. Plain text, text with icons, EditBox text and tooltip rows use the same rule, for measuring and for drawing.
- [ ] A letter before an inline icon has the width of a last letter, and no pair crosses the icon. Drawing starts the text after an icon on a whole pixel; measuring and wrapping do not round it. A color code changes nothing.
- [ ] A change of the effective scale or of the screen size measures the text again, because the steps are whole screen pixels. In a fixed width the number of lines can change, so an automatic height follows, and the anchors on it.
- [ ] A white space without a picture ends a line with `floor((P + 3) / 4)` as its bitmap width. It is not trimmed: `n` spaces are `n - 1` steps and one end width, and an empty text is 0. Its advance comes from the font.
- [ ] The letter before the caret has its step if a letter follows, else its end width. The outline room and the shadow room move the caret after one or more letters, not at the start of a line (answer 444). The x of the caret keeps its part of a unit, as the selection does.
- [ ] A font that an addon brings after texts were measured is used by the next measurement.
- [ ] Each CR LF, CR and `|n` is one line break, so a CR has no glyph and no width (VERIFIED, answer 378, c). `crates/sim-render/src/wow_markup.rs` makes the breaks when it removes the escapes.
- [ ] INFERRED: a wrapped line that is not the last one is as wide as the sum of its steps.
- [ ] INFERRED: centre and right justification use the same line width.
- [ ] Glyphs are drawn without hinting (answer 213) and without ligatures (**INFERRED**: one glyph for each letter).

## How it works

`crates/sim-base/src/render/letter_steps.rs` holds the one function that shapes text, `WowFontSystem::shape_text`. It gives cosmic-text the difference between the native step and the font advance as the letter spacing of each letter. Measuring, drawing, wrapping and the caret read its lines. Text in pieces passes the first letter of the next piece as `after`.

`crates/unicode-linebreak` is a patched copy of the crate of that name: cosmic-text takes its break points from it, and `crates/sim-base/src/render/inline_layout.rs` too. cosmic-text has no setting for the break rule and keeps its shaped words private, so this is the one place for it. It can go when cosmic-text accepts a break rule.

`crates/sim-base/src/render/known_faces.rs` remembers the face of each font family and style, so a text does not search the font database again. A new font clears it.

`crates/sim-base/src/render/known_shapes.rs` keeps the shaped texts, because the login shapes the same few texts again and again. The key holds the text, the letter after it and the whole `TextFace`; each text keeps one shape for each `ShapeLimits`. Other limits take the shaped letters of the text and only break its lines again. A new font clears it. It holds at most 2,048 shapes and 64 KiB of text and forgets the oldest ones one by one when it is full, because to free all of them stopped one call for 9 to 15 ms (measured 2026-12-31). The buffers are shared: a caller that changes one, as the caret of an EditBox does, takes its own copy. The shape cache of the glyph atlas stays beside it: it holds the placed glyphs of drawn texts for one raster scale, not the shaped lines.

In the 17 cached UI fonts (Retail install, 2026-12-26) the glyphs of U+0020, U+00A0 and U+3000 that exist are empty and have a left bearing of 0 (**VERIFIED** from `glyf` and `hmtx`).

## Tests asserting this spec

- `src/render/letter_steps_tests.rs`, with the font `tests/fixtures/overhang_font/kern.ttf`: steps, pairs, end widths, outlines, line breaks, wrap limit, letter starts, shadows, the caret and a font registered later. Two tests read game fonts; they return early only without a WoW install.
- `tests/fontstring_natural_width.rs`: the width that Lua reads, also after `SetTextHeight`, of two lines, with a shadow and wrapped.
- `tooltip_tests::a_colored_row_is_drawn_in_the_lines_that_were_measured` in `crates/sim-gui`: a tooltip row with color codes, at widths 200 to 300; `a_colored_row_with_a_shadow_…` the same with a shadow.
- `tests/wrap_display_change.rs`: the automatic height of fixed-width text after a change of the parent scale and of the window.
- `tests/inline_icon_width.rs`: icons in measured text, and a wide icon wraps it.
- `crates/sim-gui/src/iced_app/issue89_render_tests.rs`: the overhanging pixels stay visible.

## Known gaps

- Mists: a Font object that removes the shadow leaves the old `x` in measuring and wrapping (answer 444). The simulator removes it.
- The selection of an EditBox is not drawn. Native makes it wider by the outline room and the shadow room (answer 444).
- The break list of answer 291 is taken as complete (**INFERRED**): the Unicode rules also break after an em dash and between some symbols, and the client list does not name them.
- Tooltip rows are drawn without their shadow. Their line breaks keep its room.
- INFERRED: a letter without a picture that is no white space keeps its step at the end.
- A letter that the font file does not have keeps the advance of the font that draws it.
- Fixed-width text is not modelled, nor the `FILTER` flag: there the end width takes `left bearing * k` without rounding (answer 304).
- After a changed `SetTextHeight` native draws the bitmaps of the old face at the new size; the simulator draws the outlines at the new size. The steps are the native ones; the letters are sharper.
- UNKNOWN: whether the client cuts glyph ink at the FontString rect. The simulator cuts it.
