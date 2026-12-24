# Rectangle geometry queries

Lua frame geometry getters report a frame's resolved rectangle or its stored dimensions when no valid rectangle is available. Native evidence and implementation details belong in [rectangle-query validity](../wiki/investigations/rect-query-validity.md).

## What it must do

- [x] On Retail, resolve a dirty direct anchor target before the dependent position query.
- [ ] For both Retail 12.1.5.70688 and PTR 12.1.7.70668, use a dirty target's rectangle only after resolution, when anchor-invalidated is clear and cached rectangle-valid is set. A clean target skips its own layout resolution and the invalidated-flag check, but still requires cached validity.
- [x] A clean non-root query without pending layout work must not require exclusive access to `SimState`; clean bounds and hit queries take no mutable state borrow.
- [x] A settled clean bounds, hit or queryable getter runs one linear pending check with no layout computation. After an edit, a query scans pending work once and resolves each reachable anchor target once (linear). Test-only counters record pending scans and query layout computations; no production counter is retained.
- [x] Bounds and hit queries memoize visited anchor targets per query, so a transitive anchor chain takes linear work.
- [x] `IsRectValid()` reads cached rectangle-valid bit 0. It does not resolve layout (item 45: Retail `0x1407d4e90`, Forever `0x14089b560`).
- [x] VERIFIED (W1 Retail 70688): a size or scale change or `ClearAllPoints()` immediately clears cached validity on the frame, its children and reverse anchor dependents, transitively, regardless of visibility. Equal sizes and NaN do not invalidate. VERIFIED (Forever 70707): size and scale changes invalidate the frame and its children. INFERRED: apply the shared rule to Forever anchor dependents and PTR; Forever's immediate `ClearAllPoints()` cache-invalidation result is UNKNOWN and not asserted. The public `SetPoint()` invalidation gate remains UNKNOWN.
- [x] VERIFIED (W3 Retail): a getter resolves the invalidated frame synchronously, not its dependents. An explicit getter on a dependent resolves its dirty targets first. UNKNOWN (W2): whether a zero-delay timer runs before the layout drain. Preserve existing tick order.
- [x] CLEANROOM-VERIFIED (item 5, Retail 70688 / Forever 70707): filter independent dirty roots by effective visibility (`0x14050e3c0` / `0x140520f30`). A visible dependent resolves a dirty anchor target regardless of visibility in the same pass (`0x14050e6a0` / `0x140521210`). A hidden independent root can remain dirty if there is no demand. Resolve a hidden `GetRect()` receiver directly (`0x1407c8160` / `0x14088efd0`); `IsRectValid()` only reads cached validity.
- [x] CLEANROOM-VERIFIED (item 44, Retail 70688 / Forever 70707): Line start and end targets are ordinary anchor targets in the reverse graph, so the dirty pass resolves hidden targets (`0x140887de0` / `0x140886f40` -> `0x14382c530`; Forever `0x1408edca0` / `0x1408ece90` -> `0x143874c40`). Hidden Highlight, Pushed and Disabled child textures are filtered by their own effective-visible bit; a visible Button does not demand them (root filter `0x14050e452` / `0x140520fc2`).
- [x] CLEANROOM-VERIFIED (item 44, Retail 70688 / Forever 70707): a skipped dirty frame leaves the global dirty queue (`0x100` cleared) with its dirty bit (`0x2`) set. Show requeues or resolves it and `GetRect` resolves it; the simulator keeps the deferred dirty mark on skipped nodes so Show wakes them.
- [x] Keep rendering, hit testing, synchronous query paths and `ResizeToBoundsRect()` independent of the heartbeat filter. Preserve the existing PTR, Mists and Wrath passes. UNKNOWN: native zero-delay timer order and the full set of consumers beyond verified anchors, containment children and line endpoints.
- [x] `GetWidth()`, `GetHeight()` and `GetSize()` use the queried frame's stored dimensions when its resolved rectangle is invalid.
- [x] `SetSize()` writes the same stored width and height values as the corresponding `SetWidth()` and `SetHeight()` calls.
- [x] `GetBoundsRect`, `IsMouseOver` and `Intersects` must see a resized transitive anchor target even when a prior getter consumed its queue entry. Preserve their existing rectangle eligibility rules.
- [ ] Keep render and hit-test geometry eligibility unchanged.
- [ ] Treat sibling chains that resolve without a valid containment-parent rectangle as INFERRED, not as verified native behavior.

### `GetBoundsRect` (clean-room 164)

VERIFIED for Retail, INFERRED for the other clients.

- [ ] The result is the union of the valid rectangles of the frame, also when it is hidden, and of its shown regions and shown child frames, recursively. Alpha 0 counts. A hidden child frame excludes its descendants.
- [ ] A frame without a valid rectangle of its own still holds its regions and children.
- [ ] Rectangles of zero width or height take part. A Line counts with its layout rectangle, without its thickness.
- [ ] A ScrollFrame leaves out its scroll child.
- [ ] The result is `left, bottom, width, height` in the effective scale of the frame. INFERRED from "no positive extent in both dimensions": a union without a positive width and height gives `0, 0, 0, 0`.

### FontString automatic extent (item 45)

- [x] VERIFIED (Retail 70688 / Forever 70707): a fresh FontString centered on a valid parent is dirty after `SetPoint`. `GetStringWidth()` and `GetStringHeight()` return positive zero. `GetRect()` or `GetScaledRect()` resolves a valid rectangle around the anchor midpoint with the minimum extent below (Retail `0x140523d84` / `0x140523f8e`; Forever `0x1405369f4` / `0x140536bfe`).
- [x] VERIFIED: assigning `''` to a fresh or already-empty FontString does not clear measured state or change rectangle validity. Setting different nonempty text or clearing nonempty text with `''` or `nil` invalidates geometry and discards the old measurement (Retail `SetText` `0x14082d460`, storage `0x140521db0`, invalidator `0x14051f8c0` with cache clear `0x14051f8d6` and queue `0x14050d2a0`; Forever `SetText` `0x1408273b0`, invalidator `0x140532530`).
- [ ] VERIFIED: after clearing and resolving, both string metrics return zero, both automatic extents are the minimum, and the `CENTER` midpoint stays fixed. The new edges are not coincident and do not keep the old text extent.
- [ ] VERIFIED (item 45, Retail `GetRect` at `0x1407c8160`; Forever at `0x14088efd0`): `GetRect()` multiplies the four raw values by one rounded `f32` reciprocal of effective scale (field `+0x110`). `GetScaledRect()` keeps the raw values. At scale `1.1`, a left edge of `16.5` converts to `0x416fffff`, not to the division result `15`.
- [ ] A FontString without text (never set, `SetText("")`, `SetText(nil)`, `ClearText()`) and without an explicit size: `GetWidth()` and `GetHeight()` are 1; `GetStringWidth()`, `GetStringHeight()` and `GetNumLines()` are 0. With an explicit width, `GetWidth()` is that width and `GetHeight()` is 1, also with word wrap (**VERIFIED** Mists and Retail, answer 217; **INFERRED** the other clients).
- [ ] The width and height of a FontString region that no explicit size sets are at least 1 UI unit, in the region's own units: its scale does not change the value (**VERIFIED** Mists and Retail, answer 217). This replaces the item 45 reading of the native constant `0x3a4ccccd` as `0.00078125` UI units; it is 1 UI unit in native coordinates (**INFERRED**). With one anchor the rectangle resolves: `TOPLEFT` puts the bottom 1 below the top, `BOTTOM` the top 1 above the bottom, `CENTER` half a unit on each side. A change from text to empty text discards the old size. Whether a Texture or a Frame has the same minimum, and an explicit size below 1, are **UNKNOWN**.
- [x] Simulator compatibility: formatting an empty string stores `''` for `GetText()` without invalidating an already-empty rectangle. Changing a measurement input does not reopen the repeated-text gate.

### FontString setter effects (item 47)

**VERIFIED** for Retail 70688 / Forever 70707. Addresses are Retail / Forever. A native metric-slot clear and an invalidation of the FontString's own rectangle are separate actions.

| Setter | Native metric and rectangle effects | Address pair |
| --- | --- | --- |
| `SetFont`, `SetFontHeight` | Clear both slots and invalidate the rectangle for a changed non-null font handle or a forced apply. Same handle without force does neither. Identical arguments do not prove handle identity. | `0x140824400` / `0x14081e8b0`; `0x1408256e0 → 0x140521770` / `0x14081fae0 → 0x1405343e0` |
| `SetFontObject` | Same source skips the update. A new source that passes the handle change or force gate clears both slots and invalidates the rectangle. The alternate-source path is unknown. | `0x1408260b0`, gate `0x1405230a2` / `0x140820450`, gate `0x140535d12` |
| `SetTextScale` | A changed scale invalidates the rectangle, including a fixed-size rectangle. The slots clear when the font handle changes, is forced, or the flag-`0x10` arm applies. Equal scale does neither. | `0x14082f250`, compare `0x14082f812` / `0x140829080`, compare `0x140829613` |
| `SetWordWrap`, `SetNonSpaceWrap`, `SetIndentedWordWrap` | A changed flag rebuilds rendering. It leaves the metric slots cached and the rectangle valid. An equal flag skips the rebuild. | `0x140830650` / `0x14082a3c0`; `0x140829300` / `0x1408234c0`; `0x140826b20` / `0x140820e60` |
| `SetSpacing` | A changed clamped value clears only the height slot and rebuilds rendering. It preserves the width slot and rectangle validity. | `0x14082ca50`, clear `0x14082d00a` / `0x140826a00`, clear `0x140826f8b` |
| `SetMaxLines` | Stores the value without resetting metrics, rebuilding rendering, or invalidating the rectangle. | `0x140828920`, store `0x140828ecd` / `0x140822b40` |
| `SetWidth` | Always clears both slots, even for equal width. Only a changed width invalidates the rectangle. | `0x1407e2f10 → 0x140523a80` / `0x1408aa230 → 0x1405366f0` |

Simulator coverage:

- [x] A changed font resource or text scale invalidates the rectangle. Font and scale updates refresh nonempty automatic extents; a repeated `SetText` or `SetFormattedText` need not do the work. An equal font source or text scale preserves validity.
- [x] Wrap flags and max lines preserve the stored automatic extent and the resolved rectangle. `SetWordWrap` and `SetNonSpaceWrap` mark rendering dirty when the flag changes. `SetIndentedWordWrap` marks rendering dirty the same way. A FontString's `SetMaxLines` and `GetMaxLines` write and read its own line limit, the value that XML `maxLines` sets and that drawing and `IsTruncated()` read; a MessageFrame's methods of the same names keep its history length. The simulator rebuilds the drawing at once after `SetMaxLines`, unlike the native row above. Spacing updates stored automatic height only. An equal width refreshes the automatic height without replacing the resolved rectangle.
- [ ] `IsTruncated()` lays out the current text again and is true when the permitted lines do not hold all of it. It is false without a font, with empty text or with a width of 0 or less. The width is the anchored width, else the explicit width; a width that only the text sets limits nothing. A line limit permits that many lines and ignores the height. Without one, the explicit or anchored height permits the lines that fit (n line heights and n - 1 spacings), at least one; an automatic height limits nothing, except with word wrap off without non-space wrap, where it holds one line. A newline at the end adds no line. Without non-space wrap, a word (word wrap on) or a line (word wrap off) wider than the width is also truncation (**VERIFIED** rules, **INFERRED** cases, Mists and Retail, answer 203 (a); **INFERRED** Wrath, Era, Anniversary, PTR and Forever). A FontString without anchors is **UNKNOWN**.
- [ ] A new text, width or line limit changes `IsTruncated()` in the same call sequence (**VERIFIED** Mists and Retail, answer 203 (b)). Native can keep a height that it computed under a limit after `SetMaxLines(0)`, and then stays truncated (**INFERRED**); the simulator does not.
- [ ] `GetNumLines()` counts all wrapped lines at the current width, also with word wrap off, and ignores the line limit and the height; its maximum is 1024 (**VERIFIED** Mists and Retail, the word-wrap-off count **INFERRED**, answer 203 (c); **INFERRED** the other clients).
- [ ] `GetStringHeight()` counts one line with word wrap off. With an explicit width it counts the line limit, else the lines that fit in the explicit height; without an explicit width, for example with two anchors, it counts all lines. It never reads a size from anchors for this (**INFERRED**, the one line **VERIFIED**, Mists and Retail, answer 203 (c); **INFERRED** the other clients). Native returns a stored value until a new text, `SetWidth` or a rectangle resolve; the simulator measures at each call.
- [ ] The automatic height counts only the lines that the line limit permits; `SetMaxLines` alone keeps size and rectangle. Drawing cuts as the cut rule below says.
- [ ] One cut rule applies to a FontString with word wrap on or off (**VERIFIED** the mechanism, **INFERRED** the cases, Mists and Retail, answer 206; **INFERRED** Wrath, Era, Anniversary, PTR and Forever). Text that fits is drawn unchanged. It fits when its lines are not more than permitted and, without non-space wrap, no word (word wrap on) or line (word wrap off) is wider than the width. Permitted are `maxLines` lines, else the lines that fit in the explicit or anchored height, at least one; an automatic height limits nothing. Otherwise the drawn text is the longest start that fits with "..." after it, with at most one space removed before "..."; "..." can follow a part of a word. "..." is drawn exactly when `IsTruncated()` is true. The stored text, `GetText()`, `GetStringWidth()`, `GetStringHeight()` and `GetNumLines()` do not change. A width that the text sets never cuts for width. CENTER and RIGHT place cut text by its own width.
- [ ] A FontString with word wrap off and no non-space wrap draws its first line only, also when a newline ended it; a later line that is lost or wider than the width cuts the first one (**VERIFIED** one line and the "...", answer 205; the later wider line is **UNKNOWN** natively). Its automatic height is one line. Native can keep a two-line automatic height after `SetWordWrap(false)` (Retail **INFERRED**, Mists **UNKNOWN**); the simulator does not copy this order effect.
- [ ] With word wrap on and no non-space wrap, a word wider than the width ends the text: its line is cut with "..." and no later text is drawn; earlier lines stay. With non-space wrap the word continues on the next line, also with word wrap off (**INFERRED**, answer 206 (3) and (4)).
- [ ] "..." has the color that is active at its position in the source text (**VERIFIED** color stack, **INFERRED** result). A link that the cut runs through is closed after "...", so "..." is part of its clickable rectangle, and `OnHyperlinkClick` receives the complete link and an empty text. A link that ends before the cut does not contain "..." (**INFERRED**, answer 206 (5b) and (5c)).
- [ ] The cut never splits a UTF-8 character, color code, link code, texture or atlas; a texture or atlas goes as one unit, so the simulator never draws raw markup. This differs deliberately from native, which removes the markup one character at a time and can draw literal "|T..." characters (**INFERRED**, answer 206 (5a), not checked in a live client).
- [ ] Where not even "..." fits the width, as many dots as fit are drawn; with word wrap or non-space wrap the other dots go on the next lines as far as the line limit permits. Below the width of one dot nothing is drawn (**INFERRED**, answer 206 (6)).
- [ ] A Button makes its own text FontString with one anchor (LEFT, CENTER or RIGHT from justifyH) and no size, so the Button edges do not cut or wrap the text (**VERIFIED** the anchor, **INFERRED** the result, answer 206 (7a)). The text of a Button without a text child and a check button label obey the same rule. A CheckButton with a text child draws its label once. A later change of justifyH keeps the anchor (**UNKNOWN** natively). `SetFontString` with a FontString without anchors still sets all points (**UNKNOWN** natively).
- [ ] EditBox text gets no "..." (**INFERRED**, answer 206 (7b)). EditBox, SimpleHTML, MessageFrame and tooltip lines are drawn by other code and the cut rule does not reach them.
- [ ] The simulator's line height is 1.2 × font size, rounded up without smooth scaling; it decides how many lines a height permits. The native value is **UNKNOWN** here. With `maxLines` above the lines that the height holds, native can leave the last line and its "..." undrawn (**INFERRED**, answer 206 (1)); the simulator clips at the rectangle. A "..." after "-" or "/" can move to a new line; the simulator then can cut shorter than native.
- [ ] On each client, a change of only the indented-wrap flag or the spacing, through a Font object or `SetSpacing`, keeps the FontString rectangle (**VERIFIED** Retail and Forever, item 47; the flag **VERIFIED** Mists, answer 201; the rest **INFERRED**, also Wrath, Era, Anniversary and PTR).
- [ ] Only a FontString has a line limit. A Font object has no `SetMaxLines` or `GetMaxLines`, and `SetFontObject` and later font object updates keep the FontString's limit; XML `maxLines` on a FontString or its template sets it (**VERIFIED** Mists and Retail, answer 203, which corrects answer 201 (d); **INFERRED** Wrath, Era, Anniversary, PTR and Forever).
- [ ] A font path that differs only in case or slashes names the same file: `SetFont` and a Font object with it keep the rectangle, and `GetFont` returns the last given spelling (**VERIFIED** Mists and Retail: the face selects, answer 201; **INFERRED** the path rule and the other clients).
- [ ] Native font-handle identity, force and alternate-source paths, and separate width and height metric slots are not modeled. The simulator compares font path, height and flags, stores automatic extents separately from the resolved rectangle, and measures live in `GetStringWidth()` and `GetStringHeight()`. Those getters cannot expose a native cached result. The simulator does not model the wrap-flag inheritance-mask clears, native spacing clamp bounds, or the effect of indented/non-space wrapping and max lines on a height cache miss.

- [x] A point whose relative has no valid rectangle is skipped while another point of the region resolves; with no such point the rectangle is invalid. VERIFIED (request 82 Q2, Retail `0x14054e687` / Forever `0x140561c50`): the anchor reader reads the relative's rectangle only if it is valid, and the region is invalid if nothing else supplies the edge. INFERRED (request 94 Q3, Retail, Forever, Mists): the other points then give the rectangle, as for an XML FontString that keeps its load-time point to the old parent after `SetParent`. INFERRED: the same rule on Wrath, Era, Anniversary and PTR. A target that becomes valid marks its dependents also when its rectangle stays the same, and a point whose relative name resolves late marks its frame.

## How it works

- [Rectangle query validity](../wiki/investigations/rect-query-validity.md)
- [Layout system](../wiki/systems/layout-system.md)

## Implementation inventory

- `src/widget/frame.rs` and `src/widget/frame_defaults.rs`: cached rectangle-validity and anchor-invalidated state.
- `src/layout.rs` and `src/lua_api/state_render.rs`: compute and cache geometry validity without changing the resolved render rectangle; `ensure_layout_rects` stays the full drain for rendering, hit testing and synchronous geometry, while `ensure_heartbeat_layout_rects` applies the visible-consumer filter only to the per-tick heartbeat on Retail, PTR and Forever.
- `src/widget/registry/size_changes.rs`: synchronous setter invalidation for the frame, its children, and Retail reverse dependents; shared reachability selection `select_heartbeat_rect_work` supplies both dirty roots and the nodes that feed an active consumer; deferred roots stay in `rect_dirty_ids` and mutation-point wake helpers cover visibility, containment, anchor, and line-endpoint changes; deferring a root marks its transitive anchor-dependent closure deferred-dirty without resolving geometry, and a skipped stored node queues its still-invalid anchor-dependent closure.
- `src/lua_api/rect_geometry.rs`: resolve geometry targets and publish position and size queries.
- `src/lua_api/frame/methods/text_attribute_event/{text.rs,text/update.rs,text/formatting.rs}`: FontString text storage and separate text and font gates for automatic measurements and rectangle validity.
- `src/lua_api/frame/methods/core_state/helpers.rs` and `region.rs`: stored-size fallback and cache-only `IsRectValid()`.
- `src/widget/registry/anchor_edits.rs` and `mod.rs`: track layout and anchor invalidation.

## Tests asserting this spec

- `tests/fontstring_max_lines.rs`: line limits, `IsTruncated()`, the cut rule, the dot color, narrow widths and default Button text. `a_link_that_the_dots_cut_includes_the_dots_and_sends_no_text` in `crates/sim-gui/src/iced_app/hyperlink_tests.rs` clicks a cut link; `check_button_with_a_text_child_draws_its_label_once` in `quad_builders_tests.rs` counts the label.
- `tests/unresolved_anchor_skip.rs`: a re-parented FontString with one unresolved and one resolved point, a region anchored to it, and a target that becomes valid in place. `target_that_becomes_valid_in_place_marks_dependents_once` in `src/lua_api/state_render_tests.rs` counts the marks.
- `tests/wowless_pass.rs`: synchronous hidden-frame resize, transitive dependencies, scale changes and anchor removal; clean shared-view bounds query.
- `tests/heartbeat_layout_geometry.rs`: per-tick visibility filter for visible, hidden, ancestor-hidden, hidden-anchor-of-visible, later-shown, and hidden `GetRect()` cases; a mixed anchor branch settles the hidden target and visible dependent without settling an independently dirty hidden sibling; a shown dependent of a skipped stored hidden child resolves after a net-zero parent resize; revealing a child after inherited scaling exposes its updated rectangle; visible dependent of hidden child scale, visible line endpoint target, hidden button highlight staying invalid until shown or queried, `ResizeToBoundsRect()` with hidden dirty child, and deferred hidden chain.
- `src/lua_api/state_render_tests.rs`: shared heartbeat reachability, zero idle-tick relation work, nested visibility/resize scaling, resize-chain pending-node scaling, and unrelated field-assignment counters.
- `src/iced_app/update_tests.rs`: GUI tick visibility filter, hidden anchor-dependent bounds, requeued sole deferred root with and without an unrelated dirty control, and `ResizeToBoundsRect()` measured descendants.
- `src/lua_api/rect_geometry.rs` unit tests retain clean transitive-anchor scan counts; `src/widget/registry/anchor.rs` counts pending-chain node visits in test builds.
- `src/lua_api/rect_geometry.rs` unit tests: clean transitive-anchor queries compute no layout and run one pending scan; an edited query runs one pending scan.
- `tests/rect_geometry.rs`: invalid-size fallback, cached validity, dirty and clean target queries, resolved dimensions, setter equivalence, minimum FontString extents, and the text-change invalidation boundary.
- `tests/fontstring_empty_extent.rs`: sizes, rectangles and dependent regions of a FontString without text.
- `tests/ui_fix_7_panels.rs`: original Delves picker background position and texture selection from two supplied widget sets.
- `src/loader/tests/layout_anchoring.rs`: public-Lua cached validity before and after a geometry query.

## Known gaps (current cycle)

- [ ] Item 5 evidence covers Retail 70688 and Forever 70707 only. The R59 target-validity evidence above covers Retail 70688 and PTR 70668; do not extend it to other profiles.
- [ ] INFERRED (simulator mapping): a target with a clean own dirty entry but a dirty containment ancestor or anchor dependency is treated as effectively dirty because the resolver represents inherited invalidation through ancestor and dependency walks; this does not establish native propagation. No test asserts either distinction.
- [ ] Exact return-list arity, constructor defaults beyond item 45, callbacks, and cycle outcomes remain UNKNOWN. Item 45 does not establish exact `Delve` glyph metrics or the result for an unresolvable parent.
- [ ] The verified target gate does not prove behavior for every frame type or every edge-availability combination.
- [ ] `Intersects(self)` refreshes the same frame twice because each operand refreshes separately; preexisting and unchanged.

- [ ] `GetBoundsRect`: the client starts the right and top edges at the smallest positive float, so rectangles left of or below the screen give another result. Not modeled. UNKNOWN: the internal exclusion flags for regions and descendants.

## Out of scope

Render and hit-test eligibility, vendor UI changes, and claims of complete native layout or cycle parity.
