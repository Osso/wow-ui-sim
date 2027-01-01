# ScrollFrame child ownership

`SetScrollChild` replaces (on Wrath also clears) the designated content frame using the shared hierarchy model in `crates/sim-frames/src/lua_api/frame/methods/widget_scroll.rs`. See [widget system](../widget-system.md).

## What it must do

- [x] Replacing the designated child detaches its previous parent link, attaches the replacement to the ScrollFrame, and updates `GetScrollChild` and child enumeration.
- [ ] Every client but Wrath rejects nil, no argument, a string, a Texture and a FontString with the Lua argument error `bad argument #1 to 'SetScrollChild' (Usage: self:SetScrollChild(scrollChild))`. The client writes the source and line of the caller before it; the simulator does not, as for every argument error. VERIFIED for Retail, PTR, Forever and Mists (clean-room answer 407), INFERRED for Era and Anniversary. The old child stays.
- [ ] The ScrollFrame itself and its ancestors are refused with `<scroll frame>:SetScrollChild(): Would create a loop adding child <child>` and a second line `No Lua Taint` or `Lua Taint: <source>`, with the same evidence. An object without a name shows its object type. The message is cut to 199 bytes. Nothing changes. Wrath: the native text is UNKNOWN; the simulator raises its own error, as `SetParent` does (INFERRED).
- [ ] The current child again is a no-op: no new parent link, anchor or layout (VERIFIED for Retail and Forever). The simulator keeps the designation when `SetParent` moves the child away, so the no-op also needs the ScrollFrame as the current parent.
- [ ] The order is: argument, combat refusal for the ScrollFrame, combat refusal for the child, same child, loop (same evidence). A refusal is no Lua error: it reports `ADDON_ACTION_BLOCKED` for the refused object (INFERRED) and changes nothing. The check for secret values is not in the simulator.
- [ ] A successful call returns no values (VERIFIED for Retail and Forever).
- [ ] A successful call replaces all anchors of the child with one: `TOPLEFT` to `TOPLEFT` of the ScrollFrame, offset 0, 0. INFERRED from the client run of wowless `uiobjects.lua`. A `<ScrollChild>` in XML keeps its own anchors (simulator policy; native UNKNOWN).
- [x] Wrath: clearing with nil removes the designation and detaches the old child; effective alpha and scale no longer inherit from the ScrollFrame.
- [x] Preserve unrelated siblings and the old child's descendants. Reassigning the same child must not duplicate its parent link.

These are bounded simulator requirements corroborated by local Wowless `data/uiobjects/ScrollFrame/SetScrollChild.lua`, which unparents the old child before assigning another. They are not native-client observations, except where an item names its evidence.

## How it works

- [Widget system](../widget-system.md)
- [Scroll presentation](scrollframe-presentation.md)

## Implementation inventory

- `src/lua_api/frame/methods/widgets/slider.rs`: public setter and getter.
- `crates/sim-frames/src/lua_api/frame/methods/widget_scroll.rs`: shared assignment, clearing and cache invalidation.
- `src/lua_api/frame/methods/methods_hierarchy.rs`: parent links and inherited properties.

## Tests asserting this spec

`tests/scroll_widgets.rs`, grouped `integration` target:

- `scroll_child_replacement_detaches_old_child_without_disturbing_siblings`
- `scroll_child_rejects_everything_but_a_frame_and_keeps_the_old_child` (all but Wrath; not run yet)
- `scroll_child_refuses_a_loop_and_leaves_the_tree_alone` and `scroll_child_assignment_returns_nothing_and_the_same_child_changes_nothing` (not run yet)
- `scroll_child_nil_clears_designation_and_detaches_old_subtree` (Wrath)
- `scroll_child_same_child_reassignment_keeps_single_parent_link`

## Known gaps (current cycle)

Tests-only `3eea04853` fails both detach assertions while the same-child control passes. `/tmp/cross-version-scroll-child-ownership-proof.md` records exact commands and revision. Independent verification of `07afe68ae` passes 32 scroll-widget, seven hierarchy, and one XML ScrollChild test, plus format/check and integration compilation. The hierarchy error-routing control deliberately logs `reparent hide failure`; scroll and XML logs contain no Lua errors. Changed Rust readability passes. `/tmp/cross-version-scroll-child-ownership-verification-ledger.md` records revision-scoped proof; later docs-only changes do not invalidate it.

## Out of scope

Native ownership/callback/anchor-reset policy, implicit range-refresh timing, cross-ScrollFrame transfers, Lua custom `ScrollChild` properties, and invalid argument coercion. Existing anchor behavior is unchanged; no vendor changes.
