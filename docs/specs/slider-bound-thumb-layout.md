# Bound Slider thumb layout

Sized unanchored Textures bound to a parent Slider's `ThumbTexture` receive
engine geometry in `crates/sim-base/src/layout_slider_thumb.rs`. See [layout](../layout-system.md)
for the shared layout pipeline. Contained travel is simulator policy, not a claim
of native endpoint parity.

## What it must do

- [x] Preserve thumb dimensions; center on the track cross-axis and at the
  value midpoint. Increasing values move right horizontally and down vertically.
- [x] Preserve non-default thumb/ancestor scale in the bounded executed CPU
  render-list fixtures below, with query agreement/stability at final/max only;
  not universal scale or scale-only invalidation acceptance.
- [x] At scale 1, value, range, orientation, binding and track/thumb resize changes
  update query geometry, including synchronous queries inside `OnValueChanged`.
- [ ] Query and render admission require the same real positive finite resolved
  thumb rectangle, not binding identity alone.
- [x] Ordinary and formerly bound unanchored textures remain unresolved; unsized
  bound textures remain unresolved. Explicit thumb anchors stay authoritative.
- [x] The original MinimalSliderTemplate's `ThumbTexture` honors `useAtlasSize="true"` (20×19 from `Minimal_SliderBar_Button` in Retail and Forever). XML texture slots without Size or an explicit `useAtlasSize` use their atlas size; an explicit false does not request resizing. Atlas dimension changes dirty layout so the bound thumb moves along the track.

### Limited simulator policy — not native endpoint parity

Contained travel uses track extent minus thumb extent, without extra endpoint
insets. Oversized thumbs stay centered on the travel axis. Collapsed or non-finite
normalization centers the thumb. These policies are not measured native behavior.

Cached Blizzard consumers establish direction, not intrinsic endpoint math:
`Shared/Slider/MinimalSlider.xml` places Forward on the right and
`MinimalSlider.lua::OnStepperClicked` increments forward.
`SecureScrollTemplates.lua::UIPanelScrollBarScrollDownButton_OnClick` increments
value; `UIPanelScrollBar_OnValueChanged` passes it to vertical scroll. Separately
anchored modern `Shared/Scroll/ScrollBar.lua` thumbs also move right/down with
increasing percentage. All paths are within cached `Blizzard_SharedXML`.

## How it works

- [Shared layout](../layout-system.md)
- [Rendering](../rendering-pipeline.md)

## Implementation inventory

- `crates/sim-base/src/layout_slider_thumb.rs`: thumb geometry and resolved-rectangle eligibility.
- `src/layout.rs`: anchorless thumb layout producer.
- `crates/sim-base/src/layout_render_eligibility.rs`, `src/iced_app/strata_emit.rs`: shared admission.
- `src/lua_api/rect_geometry.rs`: resolve layout before query admission.
- `src/lua_api/frame/methods/widgets/slider.rs` and `slider/thumb_texture.rs`:
  mark Slider layout dirty after modeled mutations.
- `src/iced_app/slider_scale_tests.rs`: authored inherited/local-scale CPU render-list cases, registered through the existing test-only `strata_emit` module.

## Tests asserting this spec

Executed bounded integration cases in `tests/widget_slider.rs` cover value/range/orientation/resize geometry and rebinding/unresolved/authored-anchor controls. See [central receipt](../baselines/README.md#verified-scoped-receipts--2026-10-15) for runtime-source attribution and the full Slider group. A separate saved exact run of `slider_thumb_render_rect_tracks_mutations_without_query_side_effects` passed 1/1 on source136: CPU render-list inclusion and horizontal/vertical/value/range/size mutation, without Lua geometry queries priming layout. Independent report: `/home/osso/.local/state/wow-ui-sim/verification/slider-query-free-saved-next/report.md`. Scale remains 1; this is not GPU or whole-current-tree proof.

Library cases `slider_scale_inherited_thumb_endpoints_without_query_priming` and `slider_scale_thumb_local_endpoints_without_query_priming` in `src/iced_app/slider_scale_tests.rs` passed **2/2, 0 FAIL, exit0** at source `fb4b31b8f7b97bc460f15c0554fb39b91e8c6e2a` on 2026-10-15: ancestor scales0.5/2 and thumb-local scales0.5/1.5 at ancestor2, both orientations, each min/mid/max. They warm layout before scale changes. Within each of eight fixtures, min/mid/max CPU render-list assertions precede that fixture's first Lua geometry query: 24 endpoint observations containing 48 track/thumb rectangles in total. Query agreement and unchanged rendered rectangles are checked only at final/max. The first post-scale value change also dirties layout, so these cases do not isolate scale-only invalidation. This is executed bounded simulator-policy coverage, not a production counterexample, GPU proof, all-scale acceptance or native endpoint claim.

Saved private epoch: `/home/osso/.local/state/wow-ui-sim/verification/widget-discrete-progress-current/slider-editmode-retail-library-20261015T183908014044Z`. `focused-runtime-results.json` and full `slider-scale-two/stdout`/`stderr` record execution; `seal-lib-tests.json` identifies `artifacts/deps/wow_ui_sim-85a9bc14e8805300` (SHA256 `f528c5a7f958e3c468fb1fbc53456550c27e9e6f259a335de5fed5a89e3abaae`). Retail GUI-feature library no-run compilation completed in 6m52s, exit0, zero compiler diagnostics; guard exited without abort. Compilation alone is not runtime proof; the build summary's UNEXECUTED label predates the focused results. Independent [saved-runtime reconciliation](/home/osso/.local/state/wow-ui-sim/verification/slider-scale-next/runtime-report.md) **PASS** verifies full streams, exact cases and counts, shared sealed artifact and bounded oracle scope; [build/seal audit](/home/osso/.local/state/wow-ui-sim/verification/slider-scale-next/build-seal-report.md) is separately PASS. Existing source701 default-check evidence remains separate, not rerun or current focused-runtime proof.

## Known gaps (current cycle)

- [x] Bounded public-query/mutation and callback geometry tests passed on runtime source136.
- [x] Separate earlier [GPU receipt](../rendering-pipeline.md#combined-feedback-gpu-receipt--2026-10-15) establishes midpoint thumb visibility at its recorded source.
- [x] Source136 query-free CPU render-list mutation regression passed separately.
- [x] Execute the two non-unit-scale CPU render-list cases: sourcefb4b31b8f bounded 2/2 PASS above, independently reconciled.
- [ ] Shared positive-finite query/render admission and rejection coverage remain open; positive-sized scale fixtures do not establish rejection behavior.
- [ ] Native endpoint parity, full integration and current-source live-render acceptance remain open.

## Out of scope

Native endpoint inset/parity claims require native evidence. No vendor Lua edits,
input/drag/reverse-mode rules, foreign-parent thumb reassignment, generic visibility
patches, or non-Slider layout behavior changes belong to this bounded slice.

## The thumb texture

Clean-room answer 449, part 7. VERIFIED on Retail, PTR, Forever and Mists unless a line says otherwise; Era, Anniversary and Wrath are an assumption.

- [ ] A Slider has no thumb before XML or Lua supplies one.
- [ ] `SetThumbTexture(texture)`: the present thumb changes nothing. Another texture becomes a shown child of the slider at OVERLAY 0 without points (the points: VERIFIED on Retail, INFERRED elsewhere). The old thumb is hidden and stays a child with its points. A slider that had the texture as thumb forgets it. A written `parentKey` of the old thumb stays, also when it is `ThumbTexture`. A thumb without a written `parentKey` has no field on the slider.
- [ ] A file name, file ID or atlas name gives the present thumb a new image, or makes a thumb. `nil` keeps the image. After a known file name `GetTexture` reads the same value as after `Texture:SetTexture`. All of them show the thumb, set OVERLAY 0 and clear its points (the layer: clean-room answer 454).
- [ ] Another type gives `Usage: self:SetThumbTexture(asset)`.
- [ ] The thumb from XML takes the `drawLayer` of the `<Slider>` element that holds it, by default OVERLAY, sublevel 0. `drawLayer` and `textureSubLevel` of `<ThumbTexture>` and its anchors have no effect (answer 454; for a template element INFERRED).
