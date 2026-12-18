# Rectangle geometry queries

Lua frame geometry getters report a frame's resolved rectangle or its stored dimensions when no valid rectangle is available. Native evidence and implementation details belong in [rectangle-query validity](../wiki/investigations/rect-query-validity.md).

## What it must do

- [x] On Retail, resolve a dirty direct anchor target before the dependent position query.
- [ ] For both Retail 12.1.5.70688 and PTR 12.1.7.70668, use a dirty target's rectangle only after resolution, when anchor-invalidated is clear and cached rectangle-valid is set. A clean target skips its own layout resolution and the invalidated-flag check, but still requires cached validity.
- [x] A clean non-root query without pending layout work must not require exclusive access to `SimState`; clean bounds and hit queries take no mutable state borrow.
- [x] A settled clean bounds, hit or queryable getter runs one linear pending check with no layout computation. After an edit, a query scans pending work once and resolves each reachable anchor target once (linear). Test-only counters record pending scans and query layout computations; no production counter is retained.
- [x] Bounds and hit queries memoize visited anchor targets per query, so a transitive anchor chain takes linear work.
- [x] `IsRectValid()` reads the cached rectangle-valid flag. It does not resolve layout.
- [x] VERIFIED (W1 Retail 70688): a size or scale change or `ClearAllPoints()` immediately clears cached validity on the frame, its children and reverse anchor dependents, transitively, regardless of visibility. Equal sizes and NaN do not invalidate. VERIFIED (Forever 70707): size and scale changes invalidate the frame and its children. INFERRED: apply the shared rule to Forever anchor dependents and PTR; Forever's immediate `ClearAllPoints()` cache-invalidation result is UNKNOWN and not asserted. The public `SetPoint()` invalidation gate remains UNKNOWN.
- [x] VERIFIED (W3 Retail): a getter resolves the invalidated frame synchronously, not its dependents. An explicit getter on a dependent resolves its dirty targets first. UNKNOWN (W2): whether a zero-delay timer runs before the layout drain. Preserve existing tick order.
- [x] VERIFIED (clean room, Retail 12.1.5.70688): size setters queue invalidation without lazily resolving; `IsRectValid()` reads cached validity without resolving; geometry getters and dependent anchor queries resolve dirty targets synchronously. UNKNOWN: native heartbeat dirty-drain visibility membership. INFERRED (Wowless `asynctests.lua:522/:537/:559/:612` in-client outcomes): the per-tick heartbeat pass resolves a dirty root only when its affected geometry reaches an effectively visible frame or a rendered consumer (visible line endpoints, visible anchor dependents, containment children, and a visible button's hidden highlight slot); hidden and ancestor-hidden dirty roots without such a consumer stay invalid until shown or resolved by a getter/anchor query. Showing a frame lets the next heartbeat resolve it. Rendering, hit testing, synchronous geometry getters, bounds queries, and `ResizeToBoundsRect()` keep the full dirty drain and never rely on the heartbeat filter. PTR shares the inferred Retail/Forever heartbeat and setter rule; Mists/Wrath keep their existing layout passes.
- [x] `GetWidth()`, `GetHeight()` and `GetSize()` use the queried frame's stored dimensions when its resolved rectangle is invalid.
- [x] `SetSize()` writes the same stored width and height values as the corresponding `SetWidth()` and `SetHeight()` calls.
- [x] `GetBoundsRect`, `IsMouseOver` and `Intersects` must see a resized transitive anchor target even when a prior getter consumed its queue entry. Preserve their existing rectangle eligibility rules.
- [ ] Keep render and hit-test geometry eligibility unchanged.
- [ ] Treat sibling chains that resolve without a valid containment-parent rectangle as INFERRED, not as verified native behavior.
- [ ] INFERRED Retail policy (R88h108): a shown, singly anchored FontString with zero text extent retains a queryable zero-span rectangle when the target is valid. Keep ordinary zero-size Frame validity unchanged. The exact 70783 TextureAndText background widget supplies empty text, and the original resize layout otherwise incorporates a synthetic (1,1,1,1) rectangle. Native empty-text semantics remain UNKNOWN.

## How it works

- [Rectangle query validity](../wiki/investigations/rect-query-validity.md)
- [Layout system](../wiki/systems/layout-system.md)

## Implementation inventory

- `src/widget/frame.rs` and `src/widget/frame_defaults.rs`: cached rectangle-validity and anchor-invalidated state.
- `src/layout.rs` and `src/lua_api/state_render.rs`: compute and cache geometry validity without changing the resolved render rectangle; `ensure_layout_rects` stays the full drain for rendering, hit testing and synchronous geometry, while `ensure_heartbeat_layout_rects` applies the visible-consumer filter only to the per-tick heartbeat on Retail, PTR and Forever.
- `src/widget/registry/size_changes.rs`: synchronous setter invalidation for the frame, its children, and Retail reverse dependents; shared reachability selection `take_heartbeat_rect_dirty`; deferred roots stay in `rect_dirty_ids` and mutation-point wake helpers cover visibility, containment, anchor, line-endpoint, and live highlight-slot changes; deferring a root marks its transitive anchor-dependent closure deferred-dirty without resolving geometry.
- `src/lua_api/rect_geometry.rs`: resolve geometry targets and publish position and size queries.
- `src/lua_api/frame/methods/core_state/helpers.rs` and `region.rs`: stored-size fallback and cache-only `IsRectValid()`.
- `src/widget/registry/anchor_edits.rs` and `mod.rs`: track layout and anchor invalidation.

## Tests asserting this spec

- `tests/wowless_pass.rs`: synchronous hidden-frame resize, transitive dependencies, scale changes and anchor removal; clean shared-view bounds query.
- `tests/heartbeat_layout_geometry.rs`: per-tick visibility filter for visible, hidden, ancestor-hidden, hidden-anchor-of-visible, later-shown, and hidden-getter cases; visible dependent of hidden child scale, visible line endpoint target, hovered button highlight slot, `ResizeToBoundsRect()` with hidden dirty child, and deferred hidden chain.
- `src/lua_api/state_render_tests.rs`: shared heartbeat reachability, zero idle-tick relation work, nested visibility/resize scaling, resize-chain pending-node scaling, and unrelated field-assignment counters.
- `src/iced_app/update_tests.rs`: GUI tick visibility filter, hidden anchor-dependent bounds, requeued sole deferred root with and without an unrelated dirty control, and `ResizeToBoundsRect()` measured descendants.
- `src/lua_api/rect_geometry.rs` unit tests retain clean transitive-anchor scan counts; `src/widget/registry/anchor.rs` counts pending-chain node visits in test builds.
- `src/lua_api/rect_geometry.rs` unit tests: clean transitive-anchor queries compute no layout and run one pending scan; an edited query runs one pending scan.
- `tests/rect_geometry.rs`: invalid-size fallback, cached validity, dirty and clean target queries, resolved dimensions, setter equivalence, and the inferred empty FontString policy.
- `tests/ui_fix_7_panels.rs`: original Delves picker background position and texture selection from two supplied widget sets.
- `src/loader/tests/layout_anchoring.rs`: public-Lua cached validity before and after a geometry query.

## Known gaps (current cycle)

- [ ] Native geometry behavior outside Retail 12.1.5.70688 and PTR 12.1.7.70668 remains UNKNOWN; other-profile runs are regression checks only.
- [ ] INFERRED (simulator mapping): a target with a clean own dirty entry but a dirty containment ancestor or anchor dependency is treated as effectively dirty because the resolver represents inherited invalidation through ancestor and dependency walks; this does not establish native propagation. No test asserts either distinction.
- [ ] Exact return-list arity, constructor defaults, complete fallback for mixed valid/invalid anchors, callbacks, and cycle outcomes remain UNKNOWN.
- [ ] The verified target gate does not prove behavior for every frame type or every edge-availability combination.
- [ ] `Intersects(self)` refreshes the same frame twice because each operand refreshes separately; preexisting and unchanged.

## Out of scope

Render and hit-test eligibility, vendor UI changes, and claims of complete native layout or cycle parity.
