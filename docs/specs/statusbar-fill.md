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
- [ ] In the radial render mode the fill covers the bar; see [radial progress](radial-progress.md).
- [ ] `SetValue(value, 1)` eases out: `shown = target + (shown - target) * exp(-18 * elapsed)`, until less than 0.001 of the range is left. `GetWidth` gives the shown width.
- [ ] `SetTimerDuration` places the fill in every frame update and makes `SetValue` do nothing. `SetMinMaxValues` replaces the timer and leaves the bar without a value.
- [ ] XML and runtime templates apply `rotatesTexture`, `reverseFill`, `fillStyle` and `orientation` before `OnLoad`; an explicit value overrides the inherited one.
- [ ] XML `reverseFill` with any text but an empty one selects style Reverse, also `reverseFill="false"`. XML `fillStyle` takes STANDARD, STANDARDNORANGEFILL, CENTER and REVERSE in any letter case; another text has no effect. On one element `fillStyle` wins; of the templates and the own element the last one that sets a style wins (clean-room answer 450).

## The fill texture

Clean-room answer 449.

- [ ] Each `<BarTexture>` element makes one texture. With a template element and an own element the own texture is the fill; the texture of the template is hidden and stays a child with its points. A `parentKey` names the texture of its own element; without one the bar gets no key.
- [ ] The fill from XML is shown, also with `hidden="true"`, sublevel 0, in the `drawLayer` of the StatusBar element that holds its `<BarTexture>`, default ARTWORK. The `drawLayer` of a derived element without an own `<BarTexture>` does not move it (VERIFIED on Retail, Forever and Mists, answer 456).
- [ ] After a file name in `SetStatusBarTexture`, `GetTexture` of the fill reads the same value as after `Texture:SetTexture` (INFERRED). `""` and `nil` keep the image.
- [ ] `SetStatusBarTexture(texture)`: the present fill gives true and changes nothing. Another texture becomes the fill, a shown child of the bar at ARTWORK 0, with its points or covering the bar. The old fill is hidden. Another bar that had the texture as fill returns nil.
- [ ] A file name, atlas name or file ID gives the present texture a new image, or makes a texture. nil and "" keep the image; file ID 0 clears it. The coordinates relative to the image stay until the next frame update of the bar writes the crop; on a bar without a value and on a tiled fill they stay for good (VERIFIED on Retail, Forever and Mists, answer 456). Nothing of the tiling, wrap modes and slices of the old image stays. All of them show the fill at ARTWORK 0.
- [ ] The result is true for a texture or an image, false for nil, "" and 0. Wrath always returns true (not read there). Another type, or no argument, is a usage error.

## Known gaps

- The simulator places the fills of all bars after the `OnUpdate` scripts of ALL frames. The client places a fill after the script of the same bar, so an `OnUpdate` that runs later in the same frame reads the new rectangle there and the old one here.
- Simulator choice: every string but "" counts as an image; the client returns false for a string that names no file and no atlas.
- UNKNOWN natively: the picture between a direct `fill:SetAtlas()` and the next update. The simulator marks the bar, so the next frame update crops the new picture.
- UNKNOWN natively: bars with secret values or secret geometry.

## Implementation

- `crates/sim-frames/src/widget/statusbar_fill.rs`: fraction, corner offsets and crop, without state.
- `crates/sim-base/src/widget/registry/statusbar_marks.rs`: the marked bars.
- `crates/sim-frames/src/lua_api/frame/methods/widgets/statusbar_fill.rs`: the frame update. The renderer draws the fill as any other texture.

## Tests

- `crates/sim-frames/src/widget/statusbar_fill.rs`; `tests/widget_methods_colorselect.rs`; `src/loader/tests/special_texture_natives.rs`; `tests/xml_templates/inline_advanced/rendering_templates.rs`.
