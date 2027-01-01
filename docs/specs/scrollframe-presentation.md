# ScrollFrame presentation offsets

ScrollFrame offsets move the designated scroll child's presented subtree, not its stored anchors or logical layout. Shared geometry lives in `src/layout.rs`; rendering and mouse hit-testing consume it. See [rendering architecture](../rendering-pipeline.md).

## What it must do

- [x] Apply horizontal and vertical offsets once to the designated scroll child and its descendants, including descendants anchored outside that subtree. Positive offsets move content left/up in screen coordinates.
- [x] Preserve sibling controls, logical `GetRect`, existing callback payloads, same-value suppression, and scroll-range state. Repeating an offset must not accumulate movement; restoring zero restores presentation.
- [x] Use the scroll child's effective scale at each crossed ScrollFrame edge. Nested scroll children accumulate ancestor offsets; each viewport inherits outer scrolling but not its own offset.
- [x] Keep quads and cache-backed hit targets aligned after offset mutation, including hit-test descent and ancestor clips.
- [x] Scroll and clip the hover highlight of a button as the button itself, in the live window and in screenshots.
- [x] Clip tested solid-quad content to its viewport; disjoint nested viewports must produce no visible content, not an absent clip.
- [x] `Region:IsMouseOver` uses presented bounds for the designated child subtree, preserving logical geometry, fixed chrome, logical-rect and visibility guards, and optional margins (`offsetTop, offsetBottom, offsetLeft, offsetRight`; in the region's own units; a positive top or right and a negative bottom or left enlarge the area; all four edge comparisons are strict; VERIFIED on Mists, Retail and Forever by clean-room 165, INFERRED on the other clients). Mouse input eligibility is not a guard (see [`IsMouseOver` consumers](map-pointer-highlights.md)). Translation runs before bounds/margin comparison. This aligns the simulator's query with its presentation model; native query semantics remain unverified.

Solarity's `crates/ui/src/render/c_simple_render.rs` separates immutable geometry from ScrollFrame presentation transforms and scales offsets by child effective scale. Its render-coordinate vertical sign differs from this simulator's Y-down screen convention. This corroborates the modeled approach, not native `GetRect`, scale, or nested-scroll semantics. No vendor code is copied or modified.

## How it works

- [Layout architecture](../layout-system.md)
- [Rendering architecture](../rendering-pipeline.md)

## Implementation inventory

- `src/layout.rs`: shared scroll-ancestry presentation translation.
- `crates/sim-frames/src/lua_api/frame/methods/widget_scroll.rs`, `widgets/slider.rs`: scroll offset mutation and subtree presentation invalidation.
- `src/iced_app/strata_emit.rs`, `quad_builders_line.rs`, `masking.rs`: presented render bounds, clips, line vertices and masks.
- `src/iced_app/update_helpers.rs`, `view/hit_testing.rs`: incremental hit geometry and transformed ancestor clipping.
- `src/lua_api/frame/methods/core_state/region.rs`: presented bounds for `Region:IsMouseOver`.

## Tests asserting this spec

- `tests/scroll_widgets.rs`: public setters to solid quad positions, external anchors, child scale, repeated/reset offsets, disjoint nested clips, and cursor queries against presented bounds.
- `src/iced_app/render_hit_grid_tests.rs`: public setters to cache-backed hit movement, chrome, logical geometry and reset/no-drift behavior.

## Known gaps (current cycle)

`1529f22c0` reproduces two `Region:IsMouseOver` failures at shifted child/descendant and scale-2 content positions. `/tmp/cross-version-scroll-query-proof.md` records RED. Independent verification at `066f1fa3d` passes 35 scoped cases: 29 ScrollFrame, four `IsMouseOver`, and two `Intersects`; `cargo fmt --check`, `cargo check`, and grouped test compilation also pass. Source inspection at that revision confirmed translation before bounds/margin comparison. `d75c4a6da1` later removed the mouse-enabled guard; the logical-rect and visibility guards remain. `/tmp/cross-version-scroll-query-verification-ledger.md` records commands and logs. This is separate from the prior 52-case render/hit proof. Cached MapCanvas's query targets its viewport, not its scroll child, and is not evidence of this mismatch.

Independent final verification of `1ecc0c98c` passes 52 scoped cases: 27 scroll-widget, eight cache-backed hit, four direct hit-testing, six strata, three mask, three line, and one hover control. The four direct hit cases include both 20,000-frame chains and finish in 0.477 seconds; the initial implementation timed out at 90 seconds. Traversal-local memoization removes the introduced repeated ancestry work. Format/check pass; changed-function readability has no findings, while `strata_emit.rs` retains its pre-existing file-length-cap violation. `/tmp/cross-version-scroll-presentation-final-verification-ledger.md` records exact revisions, commands, and limitations.

`ed69bd136` reproduces the original three failures: stationary hit target, stationary quads, and unclipped disjoint nested content. `/tmp/cross-version-scroll-presentation-proof.md`.
- [ ] Direct `GetPoint` invariance, scale combined with nested input, line/mask/highlight-specific scrolling, live GPU pixels and native-client semantics remain unproven. Existing line/mask/highlight controls are not scroll-specific proof.

## Out of scope

Scroll-child ownership/replacement semantics are covered separately by [child ownership](scrollframe-child-ownership.md). This presentation contract excludes logical geometry query redesign, new mouse-over clipping/intersection semantics, automatic range refresh, new ScrollBox behavior, vendor changes, unrelated clipping/drag redesign and performance claims. This is a bounded render/input correction, not universal ScrollFrame compatibility.
