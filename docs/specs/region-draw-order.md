# Draw order at one draw key

Regions of one frame in the same draw layer and sublevel draw in the order of a list. Frames with equal strata, raised value and level have an order too. This spec says which calls change the two orders. The key before this step is in [render groups](toplevel-render-groups.md).

Marks: VERIFIED and INFERRED are the marks of clean-room answers 438 (regions) and 488 (frames, Retail, Mists and Forever). 490 and 504 complete 488. CHOSEN is a rule of the simulator where the native behavior is unknown or not modeled.

## What it must do

- [ ] Before the list, the number of mask textures decides: fewer masks draw below. VERIFIED for Retail; for Mists the comparison order is VERIFIED.
- [ ] A region that changes from hidden to shown goes to the end of the list of its layer, so it is on top of it.
- [ ] `Show` on a shown region, `SetTexture`, `SetColorTexture`, `SetPoint` and `SetParent` to the same parent do not move a region.
- [ ] A frame that is shown, or one of whose ancestors is shown, builds its list in attach order: creation, or `SetParent` to this frame. Earlier shows of single regions do not count.
- [ ] `SetDrawLayer` with a new layer or sublevel puts a shown region at the end of the list. For a hidden region it only stores the values. Equal values change nothing.
- [ ] A region with a new parent is at the end of the attach order of that parent.
- [ ] CHOSEN: the end of a roleset filter counts as a show of the frame.
- [ ] A visible frame that gets a new parent and stays visible keeps its region list. VERIFIED.
- [ ] CHOSEN: regions with different texture files keep the list order. The client compares two draw settings, a blend value and the identities of the loaded texture and mask first, also between two frames. The simulator does not model them: it cannot know the addresses. The stable list order is the rule of the simulator, so its result at a tie of different textures is one of the possible native results.
- [ ] Regions of two frames at one level mix: layer, sublevel and mask count decide before the order of the frames. VERIFIED.
- [ ] At a full tie outside a render group, the frame that became visible last draws first, so it is below. VERIFIED.
- [ ] A show of a parent shows its children in child-list order: at a full tie the earlier child is on top. VERIFIED. Hidden children do not take part.
- [ ] `Show` on a visible frame, a level or strata change and back, `SetParent` while the frame stays visible, and a show of one of its regions do not change the place of a frame. A frame that becomes hidden and visible again gets a new place. VERIFIED.
- [ ] In a render group the root draws first, then its visible descendants in child-list order, a later child on top. Hide and show do not change this order, `SetParent` away and back does. VERIFIED for flattened and toplevel frames (answer 504: Retail, Mists and Forever); INFERRED for the other groups. So a `BACKGROUND` 0 texture of the toplevel `ItemRefTooltip` is below its `NineSlice.Center`; that of `GameTooltip`, which is no group, is above it after one show of both.
- [ ] On a show the parent becomes visible before its children, so at a full tie it is on top of them (order of the entries VERIFIED, result INFERRED). A new visible frame gets its place when it is created with its parent, before its templates and children. VERIFIED.
- [ ] Start or end of a render group or frame buffer does not change the place of a frame. A hide and show inside a group does. VERIFIED.
- [ ] CHOSEN: regions without a parent draw above the frames of an equal key, in their own order.
- [ ] The cached draw lists are equal to a full build after each of these calls.

## Out of scope

- The order in which `next` or a pool gives its objects.
- The texts of tooltip rows: the tooltip draws them itself.

## Implementation

- `crates/sim-base/src/widget/frame.rs`: `region_order` is the place in the child list of the parent. `show_order` is the moment when a frame became visible or a region was shown. Both use one counter.
- `crates/sim-base/src/widget/registry/mod.rs`: `note_region_shown`, `note_frames_visible` (one walk for each show, which skips hidden subtrees), `note_attached`.
- `crates/sim-base/src/lua_api/state_render_order.rs`: `region_draw_place` for the regions of a frame, `compare_frames` for two frames; the mask count in `Rank`.
- `src/lua_api/state_render.rs`: `change_mask_textures`.

## Tests

- `src/lua_api/state_render_order_tests.rs`: one test for each rule, and the lists against a full build.
- `crates/sim-gui/src/iced_app/incremental_draw_tests.rs`: `incremental_draw_of_a_new_region_order_equals_a_complete_draw`.
- `src/lua_api/state_render_tests.rs`: `show_visible_region_merges_into_the_cached_buckets`.
- `tests/render_order.rs`: `set_texture_keeps_the_place_of_a_region_among_its_siblings`.
