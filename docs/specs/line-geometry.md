# Line geometry

Screen geometry of `Line` regions. Endpoint and layout code is in
`src/layout_line.rs`; drawing is in `crates/sim-gui/src/iced_app/`.

## What it must do

- [ ] INFERRED (issue #90; clean-room request 126 asks for the unit): endpoint
  offsets and thickness are in the line's own units. Its effective scale applies
  to them, also after a later `SetScale` of an ancestor.
- [ ] The anchor point uses the screen rect of the anchor target, which already
  holds the target's scale.
- [ ] `GetStartPoint` and `GetEndPoint` return the offsets as set.
- [ ] A clipping ancestor cuts the drawn stroke and its texture coordinates at
  its edges. A stroke that reaches into the clip shows even when both ends are
  outside it.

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
