# Tooltip measured row heights

On all clients but Wrath, tooltip row heights come from the row's own left FontString, not from a
fixed font-size pair or a universal line-height multiplier. Source:
`src/tooltip_measure.rs` (`measure_native_tooltip`, `native_line_font`) and
`src/lua_api/frame/methods/widgets/tooltip/line_frames.rs` (row FontString
creation and row fonts). Native evidence: WM63-L23 section 3, Retail
12.1.5.70688.

## What it must do

- [x] A row's height is the measured height of that row's left FontString, using
      the FontString's font file, font size, text scale, line spacing and
      smooth-scaling flag.
- [x] A wrapped row is measured at its assigned wrap width minus the row inset
      and attachment reservation, so a wrapped description produces a row
      several text lines tall.
- [x] The tooltip height is the outer padding (20.48 plus explicit top and
      bottom), plus each visible row's measured height, plus the inter-row
      spacing before every visible row after the first, plus that row's
      attachment overflow.
- [x] Row heights are not a fixed constant times the row index: a header row and
      a body row measured in different fonts have different heights.
- [x] The measured row height is published on the row FontString, so the
      rendered rows and the tooltip frame height use the same number.
- [ ] A new row FontString takes the Font object of the last row on its side, as a
      script left it, but not a local `SetFont`. Clean room answer 391: **VERIFIED**
      on Retail, Forever and Mists, **INFERRED** on the other clients, Wrath included.

## How it works

- Row fonts: a tooltip template declares two font slots, row 1
  (`textLeft1Font`/`textRight1Font`) and row 2 (`textLeft2Font`/`textRight2Font`),
  in `Blizzard_SharedXML/SharedTooltipTemplates.xml` lines 12-15, and
  `SharedTooltip_OnLoad` (`SharedTooltipTemplates.lua` lines 16-19) applies them
  to the two XML FontStrings. Each later row copies the row before it. The
  Classic templates declare more rows: `ShoppingTooltip1` has four small ones, so
  its row 5 is small too.
- Measurement: `measure_native_tooltip` reads each row FontString's font state,
  measures the stripped text with `WowFontSystem::measure_text_height`, stores
  the result on the row FontString and sums the visible rows.
- [WM63 L23 wrap and spacing](../../../../.local/state/wow-ui-sim/handoff/native-evidence-70688/tooltip/WM63-L23-wrap-spacing.md)
  section 3 is the native source (outside the repository).
- [Tooltip wrapped content width](tooltip-wrapped-content-width.md) selects the
  width that a wrapped row is measured at.
- [Tooltip layout timing](tooltip-layout-timing.md) covers when sizing runs and
  the row anchors.
- [Tooltip attachments](tooltip-attachments.md) covers the overflow and
  reservation a measured row carries.

## Implementation inventory

- `src/iced_app/tooltip.rs` — `measure_native_tooltip` (row measurement, frame
  height, FontString height publication) and `native_line_font` (per-row font
  state).
- `src/lua_api/frame/methods/widgets/tooltip/line_frames.rs` —
  `copy_font_object_of_last_row`, which gives a new row the Font object of the last
  row on its side.
- `src/lua_api/frame/methods/widgets/tooltip/sizing.rs` — glyph measurement when
  the client sizes the tooltip, with and without the `gui` feature; the estimator
  sets the size on content changes before that.

## Tests asserting this spec

- `tests/tooltip_measured_row_heights.rs` — an item tooltip's body rows measure
  one body font and the tooltip height is the sum of the measured rows; a wrapped
  description row is several text lines tall. UI-fix-84: item 6948 publishes
  four rows on Retail (header, item level, binding, trigger-0 `Use:`) and
  three on PTR. Both tests use the GUI font system for frame and row
  measurements. The binding has the same height as the item level. The
  Retail use description has the same body font but wraps to a taller row.
  The frame must still equal the measured sum plus spacing and padding.
- `tests/tooltip_geometry_lane.rs` — the tooltip height follows a row's
  `SetFont` size.
- `tests/tooltip_added_row_font.rs` — the Font object of a new row, and row 5 of the Mists
  `ShoppingTooltip1`.
- `tests/tooltip_texture_rows.rs` — a row height adds its attachment overflow.

## Known gaps (current cycle)

- [ ] Native font files, glyph advances, baselines and exact rendered line
      heights are UNKNOWN. The arithmetic is exact only relative to the
      simulator's own measured text.
  Classification: (c) native-only. The simulator cannot infer native glyph metrics from its own font measurements.
- [ ] Builds without glyph measurement use the estimated glyph height in
      `sizing.rs`, not FontString measurement.
  Classification: (c) outside this Retail/Forever GUI runtime lane. `sizing.rs` contains the estimator, but this lane's test targets use glyph-enabled builds; the no-GUI integration target also fails to compile because unrelated existing GUI-only tests lack guards. No behavior change is made here.
- [ ] WM63 L23 is Retail-only evidence. Forever, Mists, Era and Anniversary follow it
      (**INFERRED**); Wrath keeps its own row heights.

See [tooltip item use line](tooltip-item-use-line.md) for the Retail `Use:`
row that UI-fix-84 adds to the ordinary item producer.

## Out of scope

- Wrap width selection (see [tooltip-wrapped-content-width](tooltip-wrapped-content-width.md)).
- Texture and atlas row attachment reservations (see [tooltip-attachments](tooltip-attachments.md)).
- Owner anchors, cursor placement and owner clearing.
