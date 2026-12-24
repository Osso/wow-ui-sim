# Line geometry

Screen geometry of `Line` regions. Endpoint and layout code is in
`src/layout_line.rs`; drawing is in `crates/sim-gui/src/iced_app/`.

## What it must do

- [ ] VERIFIED (clean-room 126, Retail 70688 and Mists 70631): the x and y
  offsets of `SetStartPoint` and `SetEndPoint` use the effective scale that the
  line inherits from its parent. The scale of `relativeTo` and the line's own
  scale do not apply to them. A later `SetScale` of an ancestor moves the ends.
- [ ] VERIFIED (clean-room 152, Retail 70688 and Forever 70707), INFERRED for
  other clients: with `SetIgnoreParentScale(true)` the offsets have no scale, and
  the thickness uses the line's own scale. The anchor point does not move.
- [ ] VERIFIED (clean-room 126): the drawn thickness is the set thickness times
  the effective scale of the line, with no minimum of one pixel.
- [ ] The anchor point uses the screen rect of the anchor target, which already
  holds the target's scale.
- [ ] `GetStartPoint` and `GetEndPoint` return the offsets as set.
- [ ] VERIFIED (clean-room 152, Retail and Forever), INFERRED for other clients:
  with both ends set and no `SetPoint`, the rect is the bounds of the two ends
  without the thickness. `GetRect`, `GetLeft`, `GetRight`, `GetBottom`, `GetTop`,
  `GetCenter`, `GetWidth` and `GetHeight` divide it by the line's effective
  scale. A horizontal line has zero height, a vertical line zero width.
- [ ] VERIFIED (clean-room 152, Retail and Forever), INFERRED for other clients:
  with one end set and no explicit size or texture size, the position getters,
  `GetRect` and `GetCenter` return no values, `GetWidth` and `GetHeight` return
  0, and nothing is drawn.
- [ ] VERIFIED (clean-room 126): `SetClipsChildren` clips line regions.
- [ ] INFERRED: a diagonal stroke is cut at the same rectangle, and its texture
  coordinates with it. A stroke that reaches into the clip shows even when both
  ends are outside it.

Line animations. Vendor use: the flight map and `PowerDependencyLine` grow a
line with `LineScale` x from 0.001 to 1. No vendor use of `LineTranslation` was
found.

- [ ] VERIFIED (clean-room 140): `LineScale` has the storage, modes, XML
  attributes and factors of `Scale` ([animation transforms](animation-transforms.md)).
- [ ] VERIFIED (clean-room 132, Retail 70688 and Mists 70631): `LineScale`
  rotates the stroke to the axes of the line, scales it and rotates it back.
  INFERRED from that: x scales the length, y the thickness.
- [ ] VERIFIED (clean-room 132): a `LEFT` origin is the start point, also for a
  line from right to left, `RIGHT` the end point, `CENTER` (default) the
  midpoint. `TOPLEFT` and `BOTTOMLEFT` are opposite corners at the start; they
  differ from `LEFT` only when the thickness scales.
- [ ] VERIFIED (clean-room 136): the top edge is on the left looking from start
  to end, for every direction: a line that goes right has it up, left down, up
  left, down right.
- [ ] VERIFIED (clean-room 132, 136): origin offsets act along the axes of the
  line, without the offset unit conversion of `SetOffset` and without a scale.
  One unit is 1280 unscaled UI units.
- [ ] VERIFIED (clean-room 132): `LineTranslation` uses the effective scale of
  the line, its own scale included, and positive y moves a horizontal line
  down.
- [ ] INFERRED from the native arithmetic: for slope `s = dy/dx` (y up) the
  drawn movement is `(x + s*y, s*x - y) / sqrt(1 + s*s)`. A vertical line does
  not move.
- [ ] VERIFIED (clean-room 132): plain `Translation` moves the whole line in
  screen axes, y up. Plain `Scale` scales its quad in screen x and y.
- [ ] VERIFIED (clean-room 136): the `Scale` origin is a point of the drawn
  stroke quad, thickness included ([animation transforms](animation-transforms.md)).
- [ ] VERIFIED (clean-room 132): an animation of a later order does not change
  the line before its turn, and finished orders keep their final values. After
  the finish the line has its set geometry, also with `setToFinalAlpha`.
- [ ] VERIFIED (clean-room 132): during and after a line animation,
  `GetStartPoint`, `GetThickness` and `GetRect` keep the set values. INFERRED:
  the same for plain `Translation` and `Scale` on a line. A region anchored to
  a translated region, a line end included, stays at its layout place.
- [ ] VERIFIED (clean-room 132): a mask of `AddMaskTexture` works on a line in
  screen space, as on a texture, and is not stretched along the line.
- [ ] VERIFIED (clean-room 132, 136): a region takes at most three masks. A
  fourth `AddMaskTexture` is the Lua error `Texture already has the maximum
  number of mask textures (3)`. The count is checked before a duplicate.
- [ ] UNKNOWN: a fourth mask from XML `MaskedTextures`; the simulator stores it.
- [ ] INFERRED: the renderer applies each of the three masks of a line or texture,
  and their coverages multiply. A fourth stored mask does not cut.

## How it works

- [Rendering pipeline](../rendering-pipeline.md)

The layout rect of a line is the bounds of its ends. Consumers of that rect:

- Rect getters, `IsRectValid`, `IsMouseOver`, `GetBoundsRect`, and regions
  anchored to the line.
- Hit tests and ping targets, only for a line with mouse input. A horizontal or
  vertical line has a hit area of zero size.
- `dump-tree` prints this rect. Its warning dump reports `ZERO_HEIGHT` or
  `ZERO_WIDTH` for a horizontal or vertical line.
- Not the drawing: the renderer takes the stroke, its culling bounds and its
  clip from the ends and the thickness.

## Implementation inventory

- `src/layout_line.rs`: endpoint position and layout rect of a line.
- `src/lua_api/frame/methods/button_anchor_hierarchy/animations/line_runtime.rs`:
  what the Line animations change.
- `crates/sim-gui/src/iced_app/quad_builders_line.rs`: the line quad.
- `crates/sim-gui/src/iced_app/strata_emit.rs`: render bounds and culling.
- `crates/sim-gui/src/iced_app/quad_builders.rs`,
  `quad_builders_clipping.rs`: the triangle clip.
- `crates/sim-gui/src/iced_app/masking.rs`, `src/render/shader/quad.wgsl`: masks.

## Tests asserting this spec

- `crates/sim-gui/src/iced_app/issue90_line_tests.rs`

## Known gaps (current cycle)

- One end and an explicit size or texture size: native can resolve a rect. The
  rule is UNKNOWN; the simulator has no rect, and `GetWidth` and `GetHeight`
  return the explicit size.
- `SetPoint` and both ends: UNKNOWN. In the simulator the bounds of the ends
  replace the anchored rect, and the `SetPoint` anchors decide whether the
  getters return values.
- UNKNOWN: native layout rounding, and native `IsRectValid`, `IsMouseOver`,
  `GetBoundsRect` and hit tests of a line.
