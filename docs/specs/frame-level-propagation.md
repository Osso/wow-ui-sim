# Frame-level propagation

`SetFrameLevel` changes frame ordering in the UI tree. The frame hierarchy implementation is in `src/lua_api/frame/methods/methods_hierarchy.rs`; see [layout system](../layout-system.md) for related frame behavior.

## What it must do

- [x] **INFERRED (R14 Q6):** When a frame's level changes by a delta, shift every reachable descendant in the same strata by that delta, including fixed-level descendants.
- [x] Do not recompute a descendant's level as its parent's level plus one or its stored offset during this change.
- [x] Skip a different-strata child and its subtree.
- [x] `SetUsingParentLevel(true)` gives the frame the level of its parent; `false` gives parent level + 1. The descendants move by the same delta. VERIFIED (answer 392) on Retail, PTR, Forever and Mists.
- [x] The XML attribute `useParentLevel` uses the same function, before `frameLevel`; `frameLevel` does not override `true`.
- [x] While the flag is set, `SetFrameLevel` does not change the level, and `SetParent` gives the level of the new parent. VERIFIED on Retail, INFERRED on the other clients.
- [x] `SetUsingParentLevel` keeps a fixed level (INFERRED: the flag of `SetFixedFrameLevel`) and does not change the level of a frame without a parent.

## How it works

- [Frame hierarchy and layout](../layout-system.md)
- [Rendering order](../rendering-pipeline.md)

## Implementation inventory

- `src/lua_api/frame/methods/methods_hierarchy.rs`: shifts same-strata descendants by the root level delta.
- `src/lua_api/frame/methods/core_state/strata_level.rs`: `SetFrameLevel`.
- `src/lua_api/state_frame_level.rs`: the level change of `SetFrameLevel`, `RaiseFrameLevel`, `LowerFrameLevel`, `SetUsingParentLevel` and the XML attribute.
- `src/lua_api/globals/real/frame_level_helpers.rs`: supplies the `RaiseFrameLevel` and `LowerFrameLevel` deltas.

## Tests asserting this spec

- `tests/frame_level.rs::set_frame_level_shifts_same_strata_descendants_by_delta`
- `tests/frame_level.rs::set_using_parent_level_gives_the_level_of_the_parent`
- `tests/xml_frame_strata.rs::test_xml_use_parent_level_is_applied_before_frame_level`
- `tests/xml_frame_strata.rs::test_xml_fixed_frame_level_shifts_when_parent_level_changes`
- `tests/hero_talents/rendering.rs::test_button_frame_level_change_relevels_connected_edges_on_update`

## Known gaps (current cycle)

No open verification gaps in this contract.

## Out of scope

- Frame reparenting and XML template level recalculation keep their separate behavior.
