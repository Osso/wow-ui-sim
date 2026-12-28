# Unanchored Frame Render Leak

Unanchored frames have no valid WoW rect, but the simulator render path was still assigning them a parent-origin fallback rectangle. That made inactive addon UI, such as RaiderIO's hidden-region search box, appear at startup.

## Content

### Root Cause

Lua geometry already treated unanchored frames as invalid: `GetRect()` returns no values unless a frame has anchors, is `UIParent`, or is the root frame. Rendering did not follow that contract. `build_render_list()` called `compute_frame_rect()` for every visible frame, and `compute_frame_rect()` uses `anchorless_rect()` to place anchorless frames at the parent's top-left.

That fallback is useful inside layout computation for special cases, but it is not a valid render rect for ordinary unanchored UI. RaiderIO creates a `regionBox` search `EditBox` under `UIParent` and only reparents/anchors it when debug mode is enabled. In normal mode the box remains unanchored, so the simulator drew it at `UIParent` origin.

### Fix

A region is drawn when its own rect is valid. `build_render_list()` reads `Frame::placed_rect()`, the rect and the validity that a layout stored; the mouse, the hover highlight and the clip read the same value. Every store that changes the validity marks the region for draw and hit grid.

- An ancestor without a rect does not matter. A region on a placed target is drawn and takes the mouse under a parent without a point. VERIFIED (answer 445) in the client code of Retail, Mists and Forever; INFERRED for PTR, Era, Anniversary and Wrath.
- A region whose targets end at an unplaced frame, or lead only to each other, has no valid rect. So the NineSlice of the inactive professions flyout is not drawn (VERIFIED on Forever 70707).
- A clipping ancestor without a valid rect leaves an empty area: nothing below it is drawn or takes the mouse. INFERRED: a ScrollFrame does the same to its scroll child.
- UNKNOWN: a frame with `SetIsFrameBuffer(true)` and no rect. Here its children are drawn.

An earlier repair asked for points on each ancestor, or else followed the anchor targets. It hid regions that the client draws: the bag slots of Forever and parts of `TabardFrame`, `PVPBannerFrame` and `GossipFrame`.

### Verification

- Unit tests: unanchored children and what stands on them do not enter the render list; children on a placed target do, under any parent; a clipping frame without a valid rect leaves nothing.
- `incremental_draw_tests.rs`: a frame that loses and regains its point, compared with a complete draw, and what stands on it drawn and hit or not.
- A reduced startup screenshot that creates an unanchored `AutoCompleteEditBoxTemplate` edit box no longer shows the editbox border/text at the top-left origin.

## Sources

- [strata_emit.rs](../../../crates/sim-gui/src/iced_app/strata_emit.rs) — render-list filtering and tests.
- [rect_geometry.rs](../../../src/lua_api/rect_geometry.rs) — unanchored frames have no queryable rect.
- [RaiderIO core.lua](</syncthing/World of Warcraft/_classic_/Interface/AddOns/RaiderIO/core.lua>) — creates the search region box and only anchors it in debug mode.

## See Also

- [[rendering-pipeline]] — frame render-list construction.
- [[editbox-render-text-cache]] — other EditBox rendering behavior.
