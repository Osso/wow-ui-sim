# Lua rectangle-query validity

`verified: 2026-12-20`

VERIFIED (R48): native geometry resolution follows anchor targets and checks the queried object's validity, not containment ancestors. INFERRED (R48): a child can have a valid rectangle under an unanchored parent when its own anchor target resolves.

## Symptoms and cause

VERIFIED: the PTR `CharacterBag0Slot` test failed with `expected numeric result, got nil`; this does not establish the Lua return count. VERIFIED (PTR source): the button is contained by unanchored `BagSlotCluster` but anchors directly to sibling `MainMenuBarBackpackButton`. VERIFIED (simulator source): Lua rect queries reused `frame_has_render_layout`, which checked containment ancestors and rejected the child.

## Setter invalidation and read scope

VERIFIED (W1–W3, Retail 70688): a changed size clears validity synchronously through containment and reverse anchor edges. A getter resolves only its target and the geometry it needs. A hidden target does not retain a valid bit just because a visible frame uses it. VERIFIED (answer 372; Retail, Mists, Forever): the walk follows only anchor edges; a child with an anchor elsewhere stays valid. INFERRED: the other clients do the same. All clients of the simulator share this walk. UNKNOWN: timing of a zero-delay timer relative to the native queue drain.

VERIFIED (control `ccc5dad72b`): the old implementation queued the root but retained cached validity. The assertion at `asynctests.lua:608` then aborted the callback before it scheduled completion. The simulator now tracks each invalidated frame independently of the roots it queues. A geometry query commits one frame; the next layout pass handles remaining dependents. See [regressions](../../../tests/wowless_pass.rs).

## R48 findings

- VERIFIED: position getters resolve dirty geometry, follow anchor targets, and check the queried object's rectangle validity; containment ancestors do not need rectangles unless an anchor uses them.
- INFERRED: a child with a resolvable sibling target returns numeric position and size values under an unanchored parent.
- INFERRED: invalid position queries return no usable coordinates; invalid rectangles use stored dimensions for width and height queries. UNKNOWN: exact Lua return-list arity for these branches.
- VERIFIED: `IsRectValid` reads cached validity and does not run layout first.
- UNKNOWN: exact `CharacterBag0Slot` coordinates and every protected return branch.

## R59 findings

- VERIFIED (PTR 12.1.7.70668 and Retail 12.1.5.70688): the measured target-use gate has the same masks and test order in both profiles.
- VERIFIED: a dirty target is resolved; the anchor path rejects its rect when anchor-invalidated mask 4 is set, then requires rect-valid mask 1 before using the rect.
- VERIFIED: a clean target skips resolution and the immediate mask-4 check, but still requires mask 1.
- INFERRED (simulator mapping): the simulator treats a target as effectively dirty when its own entry, containment ancestor, or anchor dependency requires resolution; it uses ancestor and dependency walks to represent invalidation propagation, which does not establish native propagation.
- UNKNOWN: native R59 behavior outside Retail 12.1.5.70688 and PTR 12.1.7.70668, complete fallback with mixed valid and invalid anchors, callback effects, general cycle policy, exact Lua return-list arity, and constructor defaults remain unmodeled.

## Heartbeat drain visibility (2026-12-17)

VERIFIED (clean room, Retail 12.1.5.70688): changed size setters request invalidation and queued work; they do not lazily set resolved validity. `IsRectValid()` reads cached validity without resolving layout. Ordinary geometry getters and dependent anchor queries resolve dirty targets synchronously. CLEANROOM-VERIFIED (item 5, Retail 70688 / Forever 70707): the native pass filters independent roots by effective visibility (`0x14050e3c0` / `0x140520f30`) and recurses into dirty anchor targets regardless of their visibility (`0x14050e6a0` / `0x140521210`). Direct `GetRect` tries resolution regardless of visibility (`0x1407c8160` / `0x14088efd0`). The zero-delay timer order and full pass membership remain UNKNOWN.

CLEANROOM-VERIFIED (item 44, Retail 70688 / Forever 70707): a Line's start and end targets are ordinary anchor targets in the reverse-dependency graph, so the dirty pass resolves them even when hidden. Retail `SetStartPoint 0x140887de0` / `SetEndPoint 0x140886f40` write endpoint slot 4 through helper `0x14382c530` (`0x14382c9db`), and resolver `0x14050e6a0` recurses without a visibility check (`0x14050e700`). Forever uses `0x1408edca0` / `0x1408ece90`, helper `0x143874c40`, and resolver `0x140521210`. Hidden Highlight, Pushed and Disabled child textures are filtered by their own effective-visible bit; a visible owner Button does not make the pass resolve them (Retail root filter `0x14050e452`, Forever `0x140520fc2`).

CLEANROOM-VERIFIED (item 44, Retail 70688 / Forever 70707): the drain removes a filtered dirty frame from the global dirty queue (bit 8, `0x100`) and leaves its dirty bit (bit 1, `0x2`) set. A later Show requeues it or takes the demand path, and `GetRect` takes the demand path. Retail drain `0x14050e7d0`, queue clear `0x14050e84d`, Show `0x14052d668-67c` -> `0x14050d370`, demand `0x14050d1c0` (`0x14051929e`), `GetRect` `0x1407c8363-375`; Forever drain `0x140521340`, clear `0x1405213bd`, Show `0x1405403a8-3bc` -> `0x14051fee0`, demand `0x14051fd30`, `GetRect` `0x14088f1c2-d4`.

VERIFIED (simulator, item 5): the base resolved a visible dependent and its hidden anchor, but its reverse walk also stored an independently dirty hidden sibling of that dependent. On Retail and Forever the heartbeat now limits that reverse walk to branches that feed an active consumer. It still updates containment children when their parent resolves and follows anchor targets without a visibility check. The initial-layout pass and the full rendering, hit-test and synchronous query paths do not use this reverse-walk filter.

On each client, a size write can invalidate a hidden dependent even if the target resolves to the same rectangle. The reverse walk queues the invalid dependent as deferred work before it skips the branch. If the skipped frame was already stored by containment, any still-invalid anchor-dependent closure is queued deferred as well. `Show()` wakes that work for the next heartbeat without a geometry query.

The walk stops at a region that is already invalid. So a region must not become valid while its target waits. A visible region always takes its hidden target into the same heartbeat. A hidden region does not: `waits_for_deferred_target` keeps it invalid when its visible parent resolves, and `invalidate_behind_deferred` does this for a region that got its first rectangle in the same heartbeat. `SetScrollChild`, the edit box and the text regions of a SimpleHTML lay out a region outside of a pass. `hold_behind_invalid_target` stores the rectangle but keeps the region invalid with its target; without it, a second change of the target did not reach the region.

An invalidation keeps the last `layout_rect`. The layout mark of the anchored regions depends on "the target moved or became valid"; the visual and hit grid marks depend only on "the rectangle is another one".

SIMULATOR POLICY: the demand graph follows containment children because inherited scale can move an external anchor dependent, and follows reverse anchor edges to find visible consumers. Hidden button state textures are not consumers. PTR keeps the previous heartbeat traversal; Mists, Wrath, Era and Anniversary keep their legacy passes.

VERIFIED (simulator, 608f): deferred heartbeat roots stay in `rect_dirty_ids`; only `heartbeat_deferred_ids` marks roots the heartbeat skipped. `WidgetRegistry::select_heartbeat_rect_work` (`src/widget/registry/size_changes.rs`) shares one reachability graph and memoized ancestor-visibility results across pending roots, defers inactive roots, and marks their transitive anchor-dependent closure deferred-dirty without resolving geometry. Deferred roots wake only at mutation points: visibility/roleset transitions wake the affected subtree, containment changes wake the child subtree, and added anchor edges and line-endpoint changes wake the reverse dependency closure from the changed frame. Non-geometry field assignments do not touch the deferral set; idle ticks perform no relation walk. `SimState::ensure_heartbeat_layout_rects` (`src/lua_api/state_render.rs`) is the shared per-tick heartbeat layout entry for GUI timer ticks (`collect_tick_dirty`), headless delay/extra/self-test ticks, OnUpdate size-change flushing, and editbox updates on Retail, PTR and Forever. VERIFIED (simulator, 608f): `SimState::ensure_layout_rects`, `rect_geometry.rs`, and `resize_to_bounds_rect` keep master's full dirty drain and synchronous getter/anchor-query paths unchanged; the 608e PTR deferred-root gate and resize descendant helper are deleted. Setter invalidation (`invalidate_rect_chain`) clears cached validity synchronously on Retail, PTR and Forever; only Retail walks reverse anchor dependents. Regression coverage: `tests/heartbeat_layout_geometry.rs`, `src/lua_api/state_render_tests.rs`, and `src/iced_app/update_tests.rs`, including the requeued-root PTR case, resize-chain pending-node scaling, and unrelated HighlightTexture field assignment.

## Simulator change

VERIFIED (simulator commits `f255ed881` and `20cbd611a`): the Lua-query-only validity check follows explicit anchor targets and implicit parent targets, and size getters use stored dimensions when the resolved queried rect is invalid. VERIFIED (simulator commit `faf99f277`): each frame has cached rectangle-valid and anchor-invalidated state maintained during layout recomputation. VERIFIED (simulator commits `faf99f277`, `edf70955b` and `45fae8c13`): `IsRectValid` reads only cached validity; the query walker inspects anchor chains, resolves changed dependencies before dependents, checks anchor-invalidated only when a target or its dependency chain was resolved, and requires cached rect-valid for both effectively dirty and clean targets. VERIFIED (diff): render and hit-test eligibility predicates remain unchanged.

INFERRED (simulator mapping, not native evidence): effective dirty state includes dirty containment ancestors and anchor dependencies because the registry and query walker represent inherited invalidation through ancestor and dependency walks.

## Verification status

VERIFIED (test inventory): `tests/rect_geometry.rs` covers invalid-size fallback, cached validity, direct dirty-target resolution, clean cached-target use, resolved dimensions and setter equivalence through Lua methods; loader tests also cover cached `IsRectValid` behavior through Lua. VERIFIED (build receipt): the Retail library/integration build at HEAD `0834e5438` includes code commit `45fae8c13` and completed with zero warnings. VERIFIED (Retail runtime): all 12 `rect_geometry` tests and two cached-validity loader tests pass; the original CVar file's stat and SHA-256 remained unchanged. The sibling-under-unanchored-parent assertion is INFERRED simulator coverage only. UNVERIFIED: PTR coverage, profile selectors and post-fix PTR integration/lib suite remain pending. See the [PTR cleanup report](../../../handoff/ptr-int-clean/REPORT.md) for suite status and receipts.

## Sources

- R48 and R59 native findings in `pr46-49-decomp-answers.md` (untracked decomp handoff)
- [Rectangle geometry query contract](../../specs/rectangle-geometry-queries.md)
- [rect_geometry.rs](../../../src/lua_api/rect_geometry.rs) — Lua rectangle getters and query validity
- [core_state/helpers.rs](../../../src/lua_api/frame/methods/core_state/helpers.rs) — size query behavior
- [region.rs](../../../src/lua_api/frame/methods/core_state/region.rs) — existing `IsRectValid` behavior
- [layout_render_eligibility.rs](../../../src/layout_render_eligibility.rs) — unchanged rendering and hit-test predicate
- [rect_geometry.rs tests](../../../tests/rect_geometry.rs) — regression cases
- [PTR cleanup report](../../../handoff/ptr-int-clean/REPORT.md) — full triage and verification receipts

## See Also

- [[layout-system]] — anchor resolution and frame geometry
- [Frame-position profile baselines](../../specs/frame-position-profile-baselines.md)
