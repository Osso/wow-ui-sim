# Layout System

The layout system computes screen-space rectangles for every frame by resolving anchor constraints against parent and sibling frames. It operates in screen coordinates (top-left origin, Y-down) and converts to WoW coordinates (bottom-left origin, Y-up) only at the Lua API boundary.

## AnchorPoint Enum

Nine positions on a frame rectangle (`src/widget/anchor.rs`):

```
CENTER  TOP  BOTTOM  LEFT  RIGHT  TOPLEFT  TOPRIGHT  BOTTOMLEFT  BOTTOMRIGHT
```

Corner points address frame edges; edge midpoints address side centers; Center addresses the geometric center. All map case-insensitively to/from WoW string format via `from_str()` / `as_str()`.

## Anchor Struct

```rust
pub struct Anchor {
    pub point: AnchorPoint,           // Point on THIS frame
    pub relative_to: Option<String>,  // Frame name (XML resolution)
    pub relative_to_id: Option<usize>,// Frame ID (Lua API, takes precedence)
    pub relative_point: AnchorPoint,  // Point on RELATIVE frame
    pub x_offset: f32,
    pub y_offset: f32,
}
```

ID takes precedence over name when both are present. A frame stores `Vec<Anchor>`, allowing multi-point constraints.

## Resolution Branches

Layout branches on `anchors.len()` (`src/iced_app/layout.rs`):

**0 anchors** — positioned at parent top-left with explicit `width * scale` / `height * scale`.

**1 anchor** (`resolve_single_anchor`) — resolves `relative_point` on the relative frame using `anchor_position()`, applies `(x_offset, -y_offset)` (Y sign flips coordinate system), then calls `frame_position_from_anchor()` to compute the frame's top-left. Width/height come from the frame's explicit fields.

**2+ anchors** (`resolve_multi_anchor_edges`) — each anchor maps to named edges in an `AnchorEdges` struct (`left_x`, `right_x`, `top_y`, `bottom_y`, `center_x`, `center_y`). `compute_rect_from_edges()` then derives position and dimensions: if both opposite edges are set, size equals their difference and explicit size is ignored. Position priority: left > right > center > parent center (horizontal); top > bottom > center > parent center (vertical). Inverted bounds (left > right) are swapped automatically.

### Center and edge constraints on an unset axis

VERIFIED (Retail audit-6 rank 11): the pinned `Blizzard_ChromieTimeUI.xml:75–108` Title has width zero and TOP plus LEFT anchors. The earlier rectangle solver used the left edge for position and returned width zero despite having its center target. The Middle atlas then crossed the zero-width parent and its centered FontString ran outside the screen. INFERRED (R88h129): if an axis has no explicit size and has a center plus exactly one consistent edge, derive the other edge by reflection about the center. Two opposite edges and positive authored sizes retain precedence. Native 70783 anchor initialization remains UNKNOWN.

## Intrinsic region sizes and wrapped text

**VERIFIED (simulator RED and GREEN, Retail visible-UI lane):** XML applies FontString text before the authored Size. An authored `(0, 20)` previously erased the measured width of both Achievement summary titles. `SetSize` now refreshes the existing auto-width producer at zero width, just as `SetWidth(0)` does. Opposing-edge spans still take precedence, including a valid zero span. R88h2 separately verifies per-axis native effective dimensions; this change does not establish full native rectangle validity for every plain Frame.

**VERIFIED (original Retail consumer and source metadata):** the two unsized Professions book page images are 512×512 and 32×512. XML initializes a free axis from accessible file dimensions; authored Size and all-points geometry retain precedence. XML texture slots also pass the requested atlas-size flag to SetAtlas, defaulting to intrinsic atlas dimensions if no Size is authored. Atlas size changes mark the region's rectangle dirty. See [file dimensions](../../specs/texture-file-dimensions.md) and [slider thumbs](../../specs/slider-bound-thumb-layout.md).

**Implied points (clean-room 227, VERIFIED):** a layer Texture or MaskTexture without a point after its XML load fills its parent (`TOPLEFT` and `BOTTOMRIGHT`), also with `useAtlasSize`, `<Size>`, hidden or a parentKey. A texture template load by `CreateTexture` or `CreateMaskTexture` does the same (clean-room 229: **VERIFIED** for Mists, one **INFERRED** link for Retail and Forever); plain `CreateTexture()`, `SetAtlas` and `SetSize` add no point. A later `SetPoint` writes only its slot, and edge points win over `CENTER` and size. A font string template load by `CreateFontString` gives one point by `justifyH` (**VERIFIED**). The runtime path does not apply the anchors of a template (gap).

**Forever LFG category (R88h93, corrected):** the 955-pixel category came from an authored `ButtonText` `Label` without a rectangle: a second synthetic text region took the text, and the layout extents then reached the screen bottom (**INFERRED**). The `CENTER` rule for atlas-sized textures was wrong and is removed. The Cover fills the button, so the `HighlightTexture` (`useAtlasSize`, 418×67) sizes it: a button slot texture uses its atlas size (**INFERRED**). The highlight stays shown when it is not hovered (**VERIFIED**, clean-room 229); see [button highlight](../../specs/button-locked-highlight-rendering.md).

**VERIFIED (simulator RED and GREEN, Game Menu):** `GetChildren` exposed animation backing widgets as frames. The original ResizeLayoutFrame consumer uses `(1,1,1,1)` for invalid child rects, so the badge was resized to include the screen origin. The public child enumeration now excludes AnimationGroup/Animation backing widgets; animation enumeration remains separate. See [the parenting contract](../../specs/animation-set-parent.md).

**INFERRED (original spellbook, Guild and Mounts consumers):** opposing horizontal anchors constrain text wrapping even with a measured automatic width. Rendering and text-height/line-count queries use the resolved local width; the line-height accessor uses the simulator's shaping metric so the spellbook's max-lines calculation budgets whole lines. Native glyph metrics are not established. See [FontString line spacing](../../specs/fontstring-spacing.md).

### FontString minimum paint height and inherited XML keys

**INFERRED (R88h102, Retail LFGFrame.xml:810–817 and Shared/LFGFrame.lua:1354–1374):** a positive FontString height below the line metric admits one line for painting and truncation; the authored rectangle and `GetHeight()` stay unchanged. The original money consumer retries only when denominations do not fit, not to change the height-4 rectangle. Actual native clipping and line metrics are UNKNOWN. Wrapped text above the minimum retains its existing height constraint.

**VERIFIED (Retail Delves consumer):** `CustomGossipFrameBaseTemplate` and `DelvesDifficultyPickerFrame` both declare `Title`; child-key repair previously selected the inherited region after the derived region had been assigned. The inherited title has a top-center anchor, which overlaps the description. Resolve duplicate keys in declaration order before repairs. The original Delves panel now uses the derived width-270, top-left title. Native handling of the separate three-line reward label at height 36 remains UNKNOWN.

## SetPoint API

`SetPoint(point, relativeTo, relativePoint, xOfs, yOfs)` (`src/lua_api/frame/methods/methods_anchor.rs`) supports flexible arg forms: `SetPoint("CENTER")`, `SetPoint("CENTER", 10, 20)`, or the full five-argument form. If an anchor with the same `point` exists it is replaced; otherwise appended. Cycle detection (`would_create_anchor_cycle()` in `registry.rs`) uses BFS and silently rejects cycles, matching WoW behavior.

`SetAllPoints(relativeTo)` sets TOPLEFT+BOTTOMRIGHT anchors to fill the target frame, clearing previous anchors.

## Display Metrics

`SimState.screen_width` and `screen_height` are literal base-canvas dimensions used by layout, before `UIParent` scale. `physical_screen_width` and `physical_screen_height` are separate physical display pixels returned by `GetPhysicalScreenSize`.

`set_screen_size(width, height)` deliberately sets both pairs one-to-one. `set_display_size(width, height)` retains physical pixels and derives the base canvas from Blizzard PixelUtil's 768-unit reference height. Frame effective scale remains independent of both inputs.

## Screen clamping

**VERIFIED (Retail 12.1.5.70688, R88n.5r):** The generic rect resolver clamps enabled frames after requested geometry is resolved and before the rect is stored or rect-change notification is sent. Queued layout and synchronous dirty-rect queries use the same calculation. Screen extents and per-frame `(left, right, top, bottom)` insets are combined after multiplying insets by effective scale. In top-left `LayoutRect` coordinates, the bounds are `x >= -left × scale`, `x + width <= screenWidth - right × scale`, `y >= top × scale`, and `y + height <= screenHeight + bottom × scale`.

**VERIFIED (Retail 12.1.5.70688, original UI):** `GameTooltip` inherits `clampedToScreen="true"`; the simulator uses the generic enable flag, not a tooltip-specific rule. See the [original consumer fixture](../../../tests/blizzard_game_tooltip_loads.rs).

**VERIFIED (Retail 12.1.5.70688, R88n.5r-q1/q2):** Suppression is a dedicated per-region bit, distinct from movement and user placement. The effective query is enabled AND not suppressed; unchanged effective enable requests do not write or queue. Accepted changes and explicit suppression writes queue geometry and dependent rectangles, never synchronously resolve. The native ClearAllPoints/final-ClearPoint propagation-clear routes are identified, and q3 verifies their distinct propagation-state predicate; simulator transitions are deferred by agreement (#1169). They are not wired directly to the suppression bit. Oversized rectangles retain size and follow left/bottom/right/top correction precedence, so the later right/top edges win rather than centering or resetting the position.

**VERIFIED ordinary inset path:** All four numeric dimensions are required (numeric-convertible strings accepted), and successful setters return zero values. Insets store without an unconditional rectangle queue. Existing anchor-input/dimension rounding happens before clamping, and clamping adds no final rounding.

**VERIFIED native, deferred implementation:** R88n.5r-q3 (tracker #1168) supplies the anchor-propagation predicate, native unit/rounding arithmetic and notification/enable-policy rules. Their simulator implementation is deferred by agreement (#1169); movement is not substituted for propagation. Public-unit numerical equivalence, loaded-owner state, the exhaustive writer census and final renderer snapping remain unproved. Current explicit-host suppression tests are conditional API proof, not public producer proof. See the screen-clamp gap investigation.

## Coordinate System

| Context | Origin | Y direction |
|---------|--------|-------------|
| LayoutRect / renderer | top-left | down |
| Lua API (GetRect, GetLeft, etc.) | bottom-left | up |

Conversion at `methods_core.rs:144`: `bottom = screen_height - rect.y - rect.height`. Y-offset sign convention: positive Y in `SetPoint` moves frame UP, which means `target_y = anchor_y - y_offset` in layout computation.

ScrollFrame presentation translation does not mutate `LayoutRect`, so `GetRect` remains logical. `Region:IsMouseOver` separately derives presented bounds after its logical-rect, visibility, and mouse-enabled guards and before bounds/margin comparison; this does not establish a general geometry-query or viewport-clipping rule. [ScrollFrame presentation offsets](../../specs/scrollframe-presentation.md) records the bounded verification.

Special case: `UIParent` (id=1 or name="UIParent") always fills the base canvas.

## Sources

- [layout-system.md](../../layout-system.md) — anchor data structures, resolution algorithms, Lua API
- [anchor-resolution.md](../../anchor-resolution.md) — resolution functions with code examples
- [display-metrics.md](../../specs/display-metrics.md) — physical-display and base-canvas contract

## See Also

- [[widget-system]] — Frame struct that stores anchors and sizes
- [[lua-api]] — SetPoint, ClearAllPoints, GetRect method implementations
- [[rendering-pipeline]] — consumes LayoutRect and applies presentation transforms for render/input geometry
- [[frame-position-baseline-drift]] — causal replay needs both display metrics and EditMode inputs
- [[ptr-pixel-rounding-probe]] — PTR native pixel-rounding semantics await live evidence
- [[consumer-selection-and-red-proof]] — selected original UI consumers and independent RED selectors
