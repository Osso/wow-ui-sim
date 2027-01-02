# Frame-level propagation

`SetFrameLevel` changes frame ordering in the UI tree. The frame hierarchy implementation is in `src/lua_api/frame/methods/methods_hierarchy.rs`; see [layout system](../layout-system.md) for related frame behavior.

## What it must do

- [x] When a frame's level changes by a delta, shift every reachable descendant in the same strata by that delta. The update stops at a fixed level: that frame and its descendants stay. VERIFIED (answer 393, static analysis) on Retail, PTR, Forever and Mists; this replaces R14 Q6.
- [x] Do not recompute a descendant's level as its parent's level plus one or its stored offset during this change.
- [x] Skip a different-strata child and its subtree.
- [x] `SetParent` gives the frame the level of the new parent + 1, whatever distance it had before. The strata goes down first; then each descendant of the same strata moves by the level change of the frame. A descendant that keeps another strata keeps its level. `SetParent(nil)` gives level 0 and, unless the strata is fixed, strata `MEDIUM`. No distance to the parent is stored. VERIFIED (answer 685, static analysis) on Retail and Forever, INFERRED on the other clients.
- [x] The XML attribute `frameLevel` uses the setter of `SetFrameLevel` (answer 685).
- [x] `SetUsingParentLevel(true)` gives the frame the level of its parent; `false` gives parent level + 1. The descendants move by the same delta. VERIFIED (answer 392) on Retail, PTR, Forever and Mists.
- [x] The XML attribute `useParentLevel` uses the same function, before `frameLevel`; `frameLevel` does not override `true`.
- [x] While the flag is set, `SetFrameLevel` does not change the level, and `SetParent` gives the level of the new parent. VERIFIED on Retail, INFERRED on the other clients.
- [x] `SetUsingParentLevel` keeps a fixed level and does not change the level of a frame without a parent. When the level is released, the next update gives the parent level.
- [x] `SetFixedFrameLevel` changes only the flag. While it is set, `SetFrameLevel` has no effect and gives no error, and `SetParent` (also to `nil`) keeps the level of the frame and of its descendants. The strata is inherited as usual. `RaiseFrameLevel` and `LowerFrameLevel` have no effect either (INFERRED: same setter).
- [x] After `SetFixedFrameLevel(false)` the level stays; the next change starts from it. Blocked changes are not applied later.
- [x] One XML definition applies `useParentLevel`, `frameLevel`, `fixedFrameLevel` in this order. An absent attribute changes nothing; `fixedFrameLevel="false"` clears the flag. Templates come first, so a level that a template fixed blocks a later `frameLevel` (INFERRED).

## How it works

- [Frame hierarchy and layout](../layout-system.md)
- [Rendering order](../rendering-pipeline.md)

## Implementation inventory

- `crates/sim-base/src/widget/frame.rs`: `move_level`, the one place that keeps a fixed level.
- `crates/sim-base/src/lua_api/frame/methods/methods_hierarchy.rs`: shifts same-strata descendants by the root level delta.
- `crates/sim-frames/src/lua_api/frame/methods/methods_hierarchy.rs`: the strata and level change of `SetParent`.
- `crates/sim-frames/src/lua_api/frame/methods/core_state/strata_level.rs`: `SetFrameLevel`.
- `crates/sim-base/src/lua_api/state_frame_level.rs`: the level change of `SetFrameLevel`, `RaiseFrameLevel`, `LowerFrameLevel`, `SetUsingParentLevel` and the XML attribute; the flag of `SetFixedFrameLevel`.
- `crates/sim-frames/src/lua_api/globals/real/frame_level_helpers.rs`: supplies the `RaiseFrameLevel` and `LowerFrameLevel` deltas.

## Tests asserting this spec

- `tests/frame_level.rs::set_frame_level_shifts_same_strata_descendants_by_delta`
- `tests/frame_level.rs::a_new_parent_keeps_the_distance_of_the_descendants`
- `tests/frame_level.rs::set_using_parent_level_gives_the_level_of_the_parent`
- `tests/xml_frame_strata.rs::test_xml_use_parent_level_is_applied_before_frame_level`
- `tests/frame_level.rs::a_fixed_frame_level_ends_the_level_update`
- `tests/xml_frame_strata.rs::test_xml_fixed_frame_level_stays_when_parent_level_changes`
- `tests/xml_frame_strata.rs::test_xml_fixed_frame_level_is_applied_after_frame_level`
- `tests/hero_talents/rendering.rs::test_button_frame_level_change_relevels_connected_edges_on_update`

## Known gaps (current cycle)

No open verification gaps in this contract.

## Out of scope

- The native level limit of 10,000.
