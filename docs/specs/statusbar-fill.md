# StatusBar fill

A StatusBar shows its value with the rectangle and the picture crop of its fill texture. VERIFIED on Retail, PTR, Forever and Mists by clean-room answer 448 unless a line says otherwise. Era, Anniversary and Wrath follow the same rules as an assumption.

## What it must do

- [ ] `SetValue`, `SetMinMaxValues`, `SetOrientation`, `SetFillStyle`, `SetReverseFill`, `SetRotatesTexture`, `SetStatusBarTexture` and a bar size change only mark the bar. The frame update of the bar, after its `OnUpdate`, places the fill. `fill:GetWidth()` directly after `SetValue` gives the old width.
- [ ] A hidden bar is not updated. It keeps the old fill until its first frame update after it is visible.
- [ ] The update sets TOPLEFT, TOPRIGHT, BOTTOMLEFT and BOTTOMRIGHT of the fill, each relative to the same point of the bar. Other points that Lua set stay.
- [ ] The empty part is rounded up to a whole unit of the bar. Simulator choice: a float error below 0.0001 adds no unit.
- [ ] Standard (0) and StandardNoRangeFill (1) keep the left or bottom edge. Reverse (3) keeps the right or top edge. Center (2) leaves half of the empty part on each side.
- [ ] `SetReverseFill(true)` sets style Reverse and `SetReverseFill(false)` sets style Standard. `GetReverseFill` reports style Reverse (INFERRED).
- [ ] A value equal to the minimum gives width 0. The fill stays shown with a valid rectangle, so regions that are anchored to it stay visible.
- [ ] A range below 0.001 is empty, or full for StandardNoRangeFill.
- [ ] A bar that never got a range ignores `SetValue`. A bar without a range or without a value is not updated: a fill without points covers the bar.
- [ ] XML gives a range only with both `minValue` and `maxValue`, and a value only with `defaultValue` too.
- [ ] The picture is cropped in proportion to the rounded fill. Every style shows the left (or bottom) part. `rotatesTexture` turns the picture and crops it along the bar. A tiled fill keeps its coordinates.
- [ ] `SetValue(value, 1)` eases out: `shown = target + (shown - target) * exp(-18 * elapsed)`, until less than 0.001 of the range is left. `GetWidth` gives the shown width.
- [ ] `SetTimerDuration` places the fill in every frame update and makes `SetValue` do nothing. `SetMinMaxValues` replaces the timer and leaves the bar without a value.
- [ ] XML and runtime templates apply `rotatesTexture` and `orientation` before `OnLoad`; an explicit value overrides the inherited one.

## Known gaps

- Render mode Radial (not on Mists) keeps the Linear behavior.
- UNKNOWN natively: the picture between a direct `fill:SetAtlas()` and the next update. The simulator marks the bar, so the next frame update crops the new picture.
- UNKNOWN natively: bars with secret values or secret geometry.

## Implementation

- `src/widget/statusbar_fill.rs`: fraction, corner offsets and crop, without state.
- `src/widget/registry/statusbar_marks.rs`: the marked bars.
- `src/lua_api/frame/methods/widgets/statusbar_fill.rs`: the frame update. The renderer draws the fill as any other texture.

## Tests

- `src/widget/statusbar_fill.rs`; `tests/widget_methods_colorselect.rs`; `tests/xml_templates/inline_advanced/rendering_templates.rs`.
