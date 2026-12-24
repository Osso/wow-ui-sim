# Line scale and clipping

A `Line` is placed by its two endpoints instead of anchors. Its offsets and thickness follow the same scale rule as other regions, and a clipping parent cuts it like its other children.

## What it must do

- [x] Endpoint offsets and thickness are in the line's own units: multiply both by the line's effective scale, whatever the scale of the endpoint's target. **INFERRED** from how `SetPoint` offsets scale.
- [x] The stored layout rectangle covers the drawn quad at every scale.
- [x] A parent with `SetClipsChildren(true)` cuts the line's rotated quad at its edges, and keeps the texture mapping of the part that remains. The part of a thick line inside the parent stays when its centre is outside.
- [x] Rebuilds that reuse the quads of unchanged frames keep the line clipped.

## Implementation inventory

- `src/layout_line.rs`: the line's layout rectangle.
- `crates/sim-gui/src/iced_app/quad_builders_line.rs`: endpoints and the drawn quad.
- `crates/sim-gui/src/iced_app/strata_emit.rs`: the bounds that decide whether a clip hides the line.
- `crates/sim-gui/src/iced_app/quad_builders_clipping.rs`: cutting rotated quads.

## Tests asserting this spec

- `crates/sim-gui/src/iced_app/line_scale_clip_tests.rs`

## Known gaps

- `GetLeft` and the other edge queries return nil for a line that has endpoints but no anchors, because its rectangle counts as invalid. Native behavior is not verified.
