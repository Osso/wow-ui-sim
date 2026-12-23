# FontString natural width

The natural width of a FontString decides `GetStringWidth`, and `GetWidth` when no width is set.

## What it must do

- [x] VERIFIED (Retail 70688, Forever 70707): the width of a line is the sum of the advances and pair spacing. When the bitmap of the last glyph ends farther right, that edge is the width.
- [x] VERIFIED: the overhang of other glyphs and the left overhang of the first glyph do not count.
- [ ] INFERRED: centre and right justification use the same line width. No test covers this rule.

## How it works

- `src/render/font.rs` — `natural_line_width`. `measure_text_advance` gives the start of text that continues on the same line.
- `src/render/glyph.rs` — line widths for justification.

## Tests asserting this spec

- `tests/fontstring_natural_width.rs`, with the font `tests/fixtures/overhang_font/overhang.ttf`.
- `crates/sim-gui/src/iced_app/issue89_render_tests.rs` — the overhanging pixels stay visible.

## Known gaps

- Text with inline icons uses advances only, also for its last glyph.
- UNKNOWN: whether the client cuts glyph ink at the FontString rect. The simulator cuts it.
