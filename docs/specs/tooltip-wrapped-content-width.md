# Tooltip wrapped content width

Tooltip content width selected before outer padding, on each client but Wrath: the intrinsic
cap, the unwrapped and explicit-minimum floors, shrink-to-fit, and the forced
wrapped size. Source: `crates/sim-base/src/lua_api/tooltip.rs` (`TooltipData::select_content_width`,
shared by all sizing paths), `crates/sim-frames/src/tooltip_measure.rs` (glyph-measured layout)
and `crates/sim-frames/src/lua_api/frame/methods/widgets/tooltip/sizing.rs` (estimated geometry on
content changes before the measurement). Native evidence: WM63-L23 section 2 and WM72, Retail
12.1.5.70688; clean room answers 336 and 337, VERIFIED on Retail, PTR, Forever and Mists.
Answer 337 corrects 336: the shrink can reduce the width. INFERRED for
Era and Anniversary: the rule of Mists. Wrath: see
[wrath-tooltip-attachment](wrath-tooltip-attachment.md).

## What it must do

- [x] A wrapped row contributes its intrinsic left text width plus the row inset
      and its attachment width reservation, capped at the custom wrap value, or at
      230.4 when no custom value is stored. A hidden left FontString still counts
      (clean room answer 336: VERIFIED on Retail and PTR).
- [x] The selected content width is the largest wrapped contribution together with
      `SetMinimumWidth`, so short wrapped-only content stays narrow.
- [x] A custom wrap value is a cap, not a floor: it never widens wrapped-only
      content and never imposes a universal minimum on the tooltip.
- [x] The `wordWrapMinWidth` that the simulator puts in its spell data does not change the
      size: no stock file reads it, and the native limit is 230.4 without a custom value.
- [x] Mists, Era and Anniversary: the row inset does not count in the width of a wrapped row,
      and the wrapped rows are not fitted again (no shrink).
- [x] An explicit custom wrap value of zero is a present cap of zero, not a request
      to restore the default.
- [x] An unwrapped row contributes its measured visible left and right text, its
      row inset and attachment reservation, and 38.4 between two visible columns.
      The widest unwrapped contribution can exceed the wrapped cap and then
      determines the available wrapping width.
- [x] A nonempty right text disables that row's requested wrap flag, also in a row of
      tooltip data; an empty or missing right text preserves the requested flag.
- [x] Shrink-to-fit starts enabled, and `ClearLines` enables it again. A wrapped row is
      re-measured at its assigned width, and the widest fitted row can reduce the selected width
      (VERIFIED on Retail, PTR and Forever). That width has the space at
      the break (VERIFIED, answer 471; answer 337 had left it open). Mists, Era and Anniversary fit
      no row and keep 230.4.
- [ ] The fitted width of a wrapped row counts its inline icons, so the row does not break once
      more at the reduced width: the stock money line stays on one line.
- [x] The shrink cannot cross the unwrapped-row or explicit-minimum floor and
      cannot increase the selected width.
- [x] A right text that any row shows stops the shrink of the wrapped rows.
- [x] `SetMinimumWidth` with force enabled sends every row through wrapped sizing
      and disables the shrink path. Such a row is also drawn wrapped, with its right text
      at the right edge. The cap stays 230.4, the minimum is a floor, and right texts do not count.
- [x] `ClearLines` sets the minimum width to 0 only without the force flag.
- [x] The selected content width is assigned to each wrapped left FontString after
      subtracting that row's inset and attachment reservation (answer 337, Q4). The inset is the
      offset argument of `AddLine` and `AddDoubleLine`. On Mists, Era and Anniversary it adds
      no width in a wrapped row, so the text gets narrower.
- [x] A build without `gui` measures a sized tooltip with glyphs, as a build with
      `gui` does; it does not keep the estimate.
- [x] Estimated geometry follows the same cap, floors and shrink floors instead of treating the custom value as a floor.

## How it works

- [WM63 L23 wrap and spacing](../../../../.local/state/wow-ui-sim/handoff/native-evidence-70688/tooltip/WM63-L23-wrap-spacing.md)
  section 2 is the native arithmetic source (outside the repository).
- [Tooltip layout timing](tooltip-layout-timing.md) covers when sizing runs and
  the row anchors, not the width selection.
- [Tooltip attachments](tooltip-attachments.md) covers the reservations this
  selection subtracts from the assigned wrap width.

## Implementation inventory

- `crates/sim-base/src/lua_api/tooltip.rs` — `TooltipWidthRow`, `TooltipData::row_wraps` and
  `TooltipData::select_content_width`: the single width-selection policy.
- `crates/sim-frames/src/tooltip_measure.rs` — `measure_native_tooltip`: glyph measurement, fitted
  re-measurement and the wrap-width assignment to the left FontString.
- `crates/sim-frames/src/lua_api/frame/methods/widgets/tooltip/sizing.rs` —
  `estimated_content_width`: the same policy with estimated text widths.

## Tests asserting this spec

- `tests/tooltip_wrap_width_lane.rs` — a sibling right column stops the
  shrink; the shrink stops at the unwrapped floor.
- `tests/tooltip_geometry_lane.rs` — custom value as cap; cap and
  `SetMinimumWidth(..., true)` assigned to the left FontString.
- `crates/sim-frames/src/lua_api/frame/methods/widgets/tooltip/sizing.rs` (`mod tests`) —
  estimated geometry cap and cap-not-floor.
- `tests/tooltip_row_source.rs` — column gap, wrapped row, longest line, minimum width, forced
  minimum width, `ClearLines`, offset and padding on each client but Wrath.
- `tests/tooltip_text.rs` — `test_wrapped_line_does_not_expand_width`: the measured width.
- `tests/tooltip_icon_row_width.rs` — the stock money line on one row.
- `tests/tooltip_word_wrap_min_width.rs` — custom wrap width on wrapped-only
  content.

## Known gaps (current cycle)

- [ ] Native header/body font metrics, glyph advances, baselines and exact
      rendered line heights are UNKNOWN; the wrap-width arithmetic is exact only
      relative to the simulator's measured text.

## Out of scope

- FontString height measurement and per-row fonts (WM63 L23 section 3); see
  [tooltip-measured-row-heights](tooltip-measured-row-heights.md).
- Texture and atlas row attachment reservations (WM63 S8L).
- Owner anchors, cursor placement and owner clearing.
