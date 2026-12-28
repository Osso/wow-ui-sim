# Draw order of the regions of a frame

Regions of one frame in the same draw layer and sublevel draw in the order of a list. This spec says which calls change the list. The key before this step is in [render groups](toplevel-render-groups.md).

Marks: VERIFIED and INFERRED are the marks of clean-room answer 438. CHOSEN is a rule of the simulator where the native behavior is unknown or not modeled.

## What it must do

- [ ] Before the list, the number of mask textures decides: fewer masks draw below. VERIFIED for Retail; for Mists the comparison order is VERIFIED.
- [ ] A region that changes from hidden to shown goes to the end of the list of its layer, so it is on top of it.
- [ ] `Show` on a shown region, `SetTexture`, `SetColorTexture`, `SetPoint` and `SetParent` to the same parent do not move a region.
- [ ] A frame that is shown, or one of whose ancestors is shown, builds its list in attach order: creation, or `SetParent` to this frame. Earlier shows of single regions do not count.
- [ ] `SetDrawLayer` with a new layer or sublevel puts a shown region at the end of the list. For a hidden region it only stores the values. Equal values change nothing.
- [ ] A region with a new parent is at the end of the attach order of that parent.
- [ ] CHOSEN: the end of a roleset filter counts as a show of the frame.
- [ ] CHOSEN: a visible frame that gets a new parent builds its list again. The answer says nothing about this case.
- [ ] CHOSEN: regions with different texture files keep the list order. The client compares two draw settings, a blend word and the address of the loaded file first; the simulator does not model them.
- [ ] CHOSEN: regions of two frames with equal strata, raised value, level, layer and sublevel compare by the same numbers, and then by ID. The native order is UNKNOWN.
- [ ] The cached draw lists are equal to a full build after each of these calls.

## Out of scope

- The order in which `next` or a pool gives its objects.
- The texts of tooltip rows: the tooltip draws them itself.

## Implementation

- `src/widget/frame.rs`: `region_order` is the place in the attach order, `show_order` the last show. Both use one counter.
- `src/widget/registry/mod.rs`: `note_shown`, `note_attached`.
- `src/lua_api/state_render_order.rs`: `region_draw_place`; the mask count in `Entry`.
- `src/lua_api/state_render.rs`: `change_mask_textures`.

## Tests

- `src/lua_api/state_render_order_tests.rs`: one test for each rule, and the lists against a full build.
- `crates/sim-gui/src/iced_app/incremental_draw_tests.rs`: `incremental_draw_of_a_new_region_order_equals_a_complete_draw`.
- `src/lua_api/state_render_tests.rs`: `show_visible_region_merges_into_the_cached_buckets`.
- `tests/render_order.rs`: `set_texture_keeps_the_place_of_a_region_among_its_siblings`.
