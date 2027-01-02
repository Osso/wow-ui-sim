# Line geometry

Screen geometry of `Line` regions. Endpoint and layout code is in
`crates/sim-base/src/layout_line.rs`; drawing is in `crates/sim-gui/src/iced_app/`.

## What it must do

Clean-room 154 has evidence for Retail and Forever only. Every rule of it here
applies to every other client (Wrath, Mists, Era, Anniversary, PTR) as INFERRED:
the simulator has no rule per client for them. Outside Retail 12, `IsMouseOver`
also answers only for a region with mouse input, as for other regions.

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
  with both ends set and no anchor of the main layout, the rect is the bounds of the two ends
  without the thickness. `GetRect`, `GetLeft`, `GetRight`, `GetBottom`, `GetTop`,
  `GetCenter`, `GetWidth` and `GetHeight` divide it by the line's effective
  scale. A horizontal line has zero height, a vertical line zero width.
- [ ] The rect, the drawn stroke, the hit area and the regions anchored to a line
  follow a target of an end that moves later, also after a tick.
- [ ] VERIFIED (clean-room 152, Retail and Forever), INFERRED for other clients:
  with one end set and no explicit size or texture size, the position getters,
  `GetRect` and `GetCenter` return no values, `GetWidth` and `GetHeight` return
  0, and nothing is drawn.
- [ ] VERIFIED (clean-room 154, Retail and Forever), INFERRED for other clients:
  with one end and both dimensions the rect resolves. The start is its top-left
  corner, the end its bottom-right corner. The dimensions come from `SetSize`,
  `SetWidth` and `SetHeight`, `SetAtlas` with its size, or a texture file
  (INFERRED: a file supplies the dimension that is not set). One dimension alone
  resolves nothing. Nothing is drawn without both ends.
- [ ] VERIFIED (clean-room 126): `SetClipsChildren` clips line regions.
- [ ] INFERRED: a diagonal stroke is cut at the same rectangle, and its texture
  coordinates with it. A stroke that reaches into the clip shows even when both
  ends are outside it.
- [ ] A line whose drawn corners (thickness, arrow caps and `Scale` included) are
  all outside the clip is not drawn and asks for no texture.

Anchor methods and XML. "Main layout" means the anchors that other regions use;
the ends are separate from it.

- [ ] VERIFIED (clean-room 154, Retail and Forever), INFERRED for other clients:
  `SetPoint`, `SetAllPoints`, `GetPoint` and `GetNumPoints` on a Line raise
  "Wrong object type for function".
- [ ] VERIFIED (clean-room 164, Retail), INFERRED for other clients:
  `SetStartPoint(point, x, y)` and `SetEndPoint(point, x, y)` anchor the end to
  the parent, as the call with `line:GetParent()`. UNKNOWN: the call with the
  point alone; the simulator then sets an end without a region.
- [ ] VERIFIED (clean-room 154): `ClearAllPoints` clears both ends and keeps the
  explicit size. Anchors of the main layout, which only XML sets, stay.
- [ ] VERIFIED (clean-room 157, Retail, Mists and Forever), INFERRED for other
  clients: a `<Line>` of a layer has no implied `SetAllPoints`. `<Anchors>`, or
  `setAllPoints="true"` without them, anchor the main layout and set no end.
- [ ] VERIFIED (clean-room 157): `<StartAnchor>` and `<EndAnchor>` anchor an end
  to the `relativePoint` of the region, else to `point`, with the offsets.
  Without `relativeTo` and `relativeKey` the region is the parent.
- [ ] VERIFIED (clean-room 157): an end without an element, or whose assignment
  failed, goes to the parent with offsets 0: the start to `TOPLEFT`, the end to
  `BOTTOMRIGHT`. A failed assignment is not tried again.
- [ ] VERIFIED (clean-room 157): failures report `has relativeTo AND relativeKey
  (bad dog, no biscuit!)`, `Couldn't find relative frame: %s` or `anchored to
  itself: %s`, each after the name of the line.
- [ ] VERIFIED (clean-room 157): the `relativeKey` walk starts at the Line and
  keeps the last region it resolved when a component is missing.

Parent bounds.

- [ ] VERIFIED (clean-room 154 and 164, Retail; 154 also Forever), INFERRED for
  other clients: `GetBoundsRect` of the parent holds the layout rect of a shown
  line, without the thickness, also with zero height or width. The whole contract
  is in [rectangle geometry queries](rectangle-geometry-queries.md).

Mouse.

- [ ] VERIFIED (clean-room 154, Retail and Forever; 164; 165 also Mists),
  INFERRED for other clients:
  `IsMouseOver` compares strictly with the layout rect and its offsets, so a
  horizontal or vertical line is not under the pointer with default offsets.
- [ ] VERIFIED (clean-room 154): mouse input does not use that rect. It needs
  both ends and uses the segment between them, the thickness times the effective
  scale, and the hit thickness of `SetHitRectThickness` (default 0, without a
  scale). `D` is the sum of the two.
- [ ] INFERRED (clean-room 154): the area is a rectangle along the segment,
  `D` wide and `D / 2` longer at each end, edges included. UNKNOWN: coincident
  ends; the simulator then uses the screen x axis.
- [ ] VERIFIED (clean-room 154): `EnableMouse(true)` and a nonempty `OnEnter`
  set with `SetScript` enable mouse input.
- [ ] Only a Line has `SetHitRectThickness` and `GetHitRectThickness`.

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
- [ ] VERIFIED (clean-room 132): a mask works on a line in screen space, as on a
  texture, and is not stretched along the line.
- [ ] VERIFIED (clean-room 262, Retail and Mists): `AddMaskTexture`,
  `GetMaskTexture`, `GetNumMaskTextures` and `RemoveMaskTexture` are methods of
  Texture only. The functions of a texture also accept a Line or a MaskTexture
  as self (INFERRED for the full call); another object is the wrong type.
- [ ] VERIFIED (clean-room 262): XML `MaskedTexture childKey` masks a Texture, a
  Line or a MaskTexture. Another object gives a warning, not a Lua error.
- [ ] VERIFIED (clean-room 132, 136; 188 for Retail and Mists, INFERRED for the
  other clients): a region takes at most three masks, hidden ones included. The
  count is checked before a duplicate. The own mask of `SetMask` or of the XML
  attribute `mask` does not count (answer 456), before or after the other masks.
- [ ] INFERRED (clean-room 188): a fourth `AddMaskTexture` is the Lua error
  `Texture already has the maximum number of mask textures (3)` and attaches
  nothing. A successful call returns nothing.
- [ ] INFERRED: XML `MaskedTextures` attaches with the function of `AddMaskTexture`, so
  the same limit applies. No XML of the Retail, PTR, Mists, Era, Anniversary and WoW
  Forever caches gives a texture more than two masks (checked 2026-12-24).
- [ ] UNKNOWN: the native result of a fourth XML mask.
- [ ] INFERRED: the renderer applies each of the three masks of a line or texture
  and its own mask, and their coverages multiply.
- [ ] VERIFIED (clean-room 188, Retail and Mists; INFERRED for the other
  clients): a mask after its own `Hide()` does not cut, at any position in the
  list. The masks after it still cut.
- [ ] INFERRED (clean-room 188): a shown mask cuts when its parent is hidden.
  Its own and inherited alpha, zero included, do not change the cut.
- [ ] INFERRED: a change of a mask redraws the regions that it cuts.
- [ ] INFERRED: a parent that clips keeps the part of a masked region that is
  inside its rect. That part is drawn once, with the mask coordinates of each
  screen position, after any number of masks and after an animated mask.

## How it works

- [Rendering pipeline](../rendering-pipeline.md)

The layout rect of a line is the bounds of its ends. Consumers of that rect:

- Rect getters, `IsRectValid`, `IsMouseOver`, `GetBoundsRect`, and regions
  anchored to the line.
- `dump-tree` prints this rect. Its warning dump reports `ZERO_HEIGHT` or
  `ZERO_WIDTH` for a horizontal or vertical line.
- Not the drawing: the renderer takes the stroke, its culling bounds and its
  clip from the ends and the thickness.
- Not mouse input: the hit grid holds the bounds of the pointer area, and the hit
  test then tests that area. Both use the set ends, not the animated stroke, and
  ignore `SetHitRectInsets`.

## Implementation inventory

- `crates/sim-base/src/layout_line.rs`: endpoint position and layout rect of a line.
- `crates/sim-frames/src/lua_api/frame/methods/button_anchor_hierarchy/anchors.rs`: the refused
  methods and the ends.
- `crates/sim-frames/src/lua_api/frame/methods/button_anchor_hierarchy/line_xml.rs`: the ends of
  an XML `<Line>`.
- `crates/sim-frames/src/lua_api/frame/methods/button_anchor_hierarchy/animations/line_runtime.rs`:
  what the Line animations change.
- `crates/sim-gui/src/iced_app/hit_area.rs`: the pointer area of a line.
- `src/lua_api/frame/methods/core_state/region.rs`: `IsMouseOver`.
- `crates/sim-frames/src/lua_api/frame/methods/misc/bounds.rs`: `GetBoundsRect`.
- `crates/sim-gui/src/iced_app/quad_builders_line.rs`: the line quad.
- `crates/sim-gui/src/iced_app/strata_emit.rs`: render bounds and culling.
- `crates/sim-gui/src/iced_app/quad_builders.rs`,
  `quad_builders_clipping.rs`: the triangle clip.
- `crates/sim-gui/src/iced_app/masking.rs`, `crates/sim-gui/src/render/shader/quad.wgsl`: masks.
- `crates/sim-gui/src/iced_app/render/rebuild.rs`: redraw after a mask change.
  Limit: a mask in another strata than its region marks only its own strata.

## Tests asserting this spec

- `crates/sim-gui/src/iced_app/issue90_line_tests.rs`
- `crates/sim-gui/src/iced_app/mask_draw_tests.rs`: which masks cut, and clips.
- `crates/sim-gui/src/iced_app/render_tests.rs`: redraw after a mask change.
- `tests/methods_texture/masks_and_misc.rs`: the mask limit.
- `tests/xml_mask_child_path.rs`: the object types that XML and the methods mask.
- `crates/sim-gui/src/iced_app/mouse_line_tests.rs`: the pointer area.
- `crates/sim-gui/src/iced_app/line_scale_clip_tests.rs` (from PR #91): clip of a
  line, its texture mapping, rebuilds that reuse quads, and the layout rect.

## Known gaps (current cycle)

- Both ends and anchors of the main layout (XML): UNKNOWN. In the simulator the
  bounds of the ends replace the anchored rect.
- The XML rules apply to a `<Line>` of a layer only. `CreateLine` with a
  template and a frame-type `Line` element get no default ends.
- The reports `Couldn't find relative key` and `Attempt to anchor to
  non-region` of clean-room 157 do not occur: the simulator's keys hold regions
  only.
- UNKNOWN: native layout rounding, float behaviour on the edge of the pointer
  area, and event delivery to a covered line.
- `ClearPoint`, `GetPointByName` and the other anchor offset methods still act on
  a Line as on a texture.
- VERIFIED (clean-room 188, Retail): the client takes two three-bit settings
  from the mask list without skipping hidden masks, so a hidden first mask is not
  the same as a removed one. The visual effect is UNKNOWN. The simulator takes
  nothing from a hidden mask.
