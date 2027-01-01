# Frame alpha gradient (edge fade)

`Frame:SetAlphaGradient(index, vector)` fades a frame at its edges. Stock `Blizzard_SharedXML/Shared/Scroll/ScrollBox.lua` uses it for lists with `SetEdgeFadeLength`. The text reveal of a FontString is another feature: [FontString alpha gradient](fontstring-alpha-gradient.md).

VERIFIED items come from clean-room answer 495 (Retail, PTR, Forever, Mists). The rest is INFERRED.

## What it must do

- [ ] VERIFIED: index 0 and index 1 each keep a vector; a call replaces only its own. Another index writes no vector, but the frame then has a gradient.
- [ ] VERIFIED: `HasAlphaGradient` is true after any call, also with a zero vector. `ClearAlphaGradient` removes both vectors and the state.
- [ ] VERIFIED: the fade applies to textures and texts, uses the rectangle of the frame that owns it, and does not need `SetClipsChildren`.
- [ ] VERIFIED: a drawing group has one gradient, not a list of the ancestors. INFERRED: a region uses its own or its nearest ancestor's gradient, at all depths.
- [ ] INFERRED from stock `ScrollBox.lua` (Retail lines 224-249): index 0 fades from the top and left edge, index 1 from the bottom and right edge.
  - Line 228 passes strength 1 with index 0 and strength 2 with index 1: `self:SetAlphaGradient(i - 1, self.edgeFade:Clone():ScaleBy(strength))`.
  - Lines 237-238: `if offset < 0.15 then firstStrength = ClampedPercentageBetween(offset, 0, 0.15)`. At scroll position 0 there is nothing above, and the first strength is 0.
  - Lines 241-242: `if offset > 0.85 then secondStrength = 1 - ClampedPercentageBetween(offset, 0.85, 1)`. At the end there is nothing below, and the second strength is 0.
  - `SetEdgeFadeLength` puts the length in y for a vertical list and in x for a horizontal one.
- [ ] INFERRED: alpha is linear from 0 at the edge to 1 at the length. The length is in units of the frame. Fades that overlap multiply. Outside the rectangle the value of the nearest edge holds.
- [ ] Drawing without any gradient costs one check for each region.

## Implementation inventory

- `crates/sim-base/src/widget/registry/edge_fade.rs`: the vectors by frame and the lookup.
- `crates/sim-frames/src/lua_api/frame/methods/misc/alpha_gradient.rs`: the methods.
- `crates/sim-gui/src/iced_app/quad_builders_edge_fade.rs`: cuts at the ends of a fade and vertex alpha.

## Tests asserting this spec

- `crates/sim-gui/src/iced_app/quad_builders_edge_fade_tests.rs`

## Out of scope

Separate render targets, and blend modes that do not use alpha.
