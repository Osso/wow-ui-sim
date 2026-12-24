# Line geometry

Screen geometry of `Line` regions. Endpoint and layout code is in
`src/layout_line.rs`; drawing is in `crates/sim-gui/src/iced_app/`.

## What it must do

- [ ] VERIFIED (clean-room 126, Retail 70688 and Mists 70631): the x and y
  offsets of `SetStartPoint` and `SetEndPoint` use the effective scale that the
  line inherits from its parent. The scale of `relativeTo` and the line's own
  scale do not apply to them. A later `SetScale` of an ancestor moves the ends.
- [ ] VERIFIED (clean-room 126): the drawn thickness is the set thickness times
  the effective scale of the line, with no minimum of one pixel.
- [ ] The anchor point uses the screen rect of the anchor target, which already
  holds the target's scale.
- [ ] `GetStartPoint` and `GetEndPoint` return the offsets as set.
- [ ] VERIFIED (clean-room 126): `SetClipsChildren` clips line regions.
- [ ] INFERRED: a diagonal stroke is cut at the same rectangle, and its texture
  coordinates with it. A stroke that reaches into the clip shows even when both
  ends are outside it.

## How it works

- [Rendering pipeline](../rendering-pipeline.md)

## Implementation inventory

- `src/layout_line.rs`: endpoint position and layout rect of a line.
- `crates/sim-gui/src/iced_app/quad_builders_line.rs`: the line quad.
- `crates/sim-gui/src/iced_app/strata_emit.rs`: render bounds and culling.
- `crates/sim-gui/src/iced_app/quad_builders.rs`,
  `quad_builders_clipping.rs`: the triangle clip.

## Tests asserting this spec

- `crates/sim-gui/src/iced_app/issue90_line_tests.rs`

## Known gaps (current cycle)

None.

## Out of scope

- `LineScale` and `LineTranslation` animations do not move line geometry.
- Masks do not apply to lines.
