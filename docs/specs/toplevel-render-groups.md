# Top-level render groups and raised levels

One sort key per frame and region gives the draw order of a strata. A render group draws as one block at the place of its root, without a change of Lua-visible strata or frame levels. See [rendering](../rendering-pipeline.md).

## What it must do

- [x] Keep a HIGH child of an unraised LOW top-level parent behind an independent MEDIUM panel, including after that panel is shown or raised.
- [x] Preserve independent HIGH, DIALOG, plain TOOLTIP and UIParent-parented GameTooltip controls above MEDIUM panels. Tooltip ownership is not parenting or raised-level inheritance.
- [ ] Toplevel, flattened, frame-buffer, clipping and scroll-child frames make render groups. A member of another strata stays in the group; members sort by strata, raised value, level, layer and sublevel.
- [ ] Outside a group, strata, then raised value, then frame level, then layer and sublevel decide, across frame subtrees. A higher level is above a lower one wherever the two frames are in the tree.
- [ ] A Cooldown's swipe and bling have the key of an `ARTWORK` 0 texture and are above it, its edge is in `OVERLAY` 0 and its countdown text is a FontString in `OVERLAY`. Against the regions of a frame at the same level (`useParentLevel`) the parts mix by these keys.
- [ ] Mouse input goes to the topmost eligible frame under the pointer. A parent above its child takes it.
- [ ] Mouse order compares strata, raised value and frame level, with the key of a group root against frames outside the group, and ignores draw layers. At a full tie the deeper frame wins (simulator choice), at any parent depth, then the frame that entered the mouse list first. A frame enters at creation, at show and when it becomes mouse-enabled. A region is in the list only while it takes input.
- [ ] The text of a FontString or of a text slot (`MessageFrame` lines) is above each texture of its layer, at any sublevel, and below the next layer. `FontString:SetDrawLayer` takes the layer and keeps the sublevel.
- [ ] A group is below the regions of other frames with its strata, raised value and level.
- [ ] A raised toplevel tooltip, as the stock `ItemRefTooltip`, draws its background frame below its rows, as `GameTooltip` does.
- [ ] Another raised toplevel frame keeps its own slot first in its group; its FontStrings stay above a NineSlice child with the same level.
- [ ] Show and hide give the same order as a new sort, with each visible member once.
- [ ] `SetFrameStrata`, `UIDropDownMenu_SetFrameStrata` (the simulator version, see below) and `SetParent` remove the quads of the moved subtree from the strata that drew them before.
- [x] Stop group and raised-level ancestry at UIParent and WorldFrame.
- [ ] Every frame has a raised value; a new frame has the value of its parent. The raise operation (`Raise`, mouse down before `OnMouseDown`, show of a toplevel frame, `StartMoving`, `StartSizing`, size change of a held resize) writes a new value of one counter into the nearest toplevel frame at or above the target, and does nothing without one or when that frame holds the current value. `Lower` writes zero the same way. Neither changes strata or frame level.
- [ ] Each frame that gets a mouse down raises, also through click propagation, before its `OnMouseDown`. A button outside its `RegisterForMouse` set, and a press on the frame that is being dragged, does neither.
- [ ] A raise goes down through children. A child whose strata differs from its immediate parent is skipped with its subtree, and a frame that holds the value already ends the walk there.
- [ ] Construction with a parent and `SetParent` to another parent copy the parent's value, zero without parent, by the same walk; the moved frame has no strata test. A toplevel frame that becomes visible through `SetParent` then raises. A strata change writes no raised value.
- [ ] On show, children show first, then the toplevel frame raises. The `OnShow` handlers of the children and of the frame run after that ([order](visibility-script-dispatch.md)). A visible frame does not raise again, and one show raises the shown frame once. `Hide` and `SetToplevel` write no raised value. `GetRaisedFrameLevel` returns the value of the frame itself.
- [x] Keep the real SpellBook paper above the reproduced BetterBlizzFrames HIGH no-portrait overlay while preserving both frames' raw state.
- [ ] XML `flattenRenderLayers` and `frameBuffer` set the same state as `SetFlattensRenderLayers` and `SetIsFrameBuffer`; each makes a render group. The instance value wins over the last value in the template chain, so `false` overrides an inherited `true`. Wrath ignores both attributes, which its schema does not declare.

- [ ] For `toplevel`, `flattenRenderLayers` and `frameBuffer`, the last applied explicit value wins: templates of a list from left to right, each after its bases, then the node; an explicit `false` removes an inherited `true`. XML frames, `CreateFrame` with a template and child frames of templates follow this. A base that two templates of one list share applies once, with the first (simulator limit).
- [ ] Each XML node applies `hidden`, then `toplevel`. A node that shows the frame raises it after its children when an earlier node made it toplevel. The end of a creation does not raise.
- [ ] The Rust `UIDropDownMenu_SetFrameStrata` changes the strata of its frame. The stock function only sets `frame.listFrameStrata` and replaces the Rust one when `Blizzard_SharedXML` loads. Wrath has no stock function of this name.
- [ ] The key and the raise rules are VERIFIED on Retail, Mists, PTR and Forever. Era, Anniversary and Wrath use the same rules (INFERRED; native behavior UNKNOWN).
- [ ] An applied `protected="true"` stays; a later `false` does not remove it. Whether native `protected` needs a permission check of the declaring file is unknown and not modeled.

## How it works

- [Rendering pipeline](../rendering-pipeline.md)
- [Native overlay investigation](../wiki/investigations/betterblizzframes-no-portrait-overlay.md)

## Implementation inventory

- `src/lua_api/state_render.rs` — listed IDs, buckets and visibility.
- `crates/sim-base/src/lua_api/state_render_order.rs` — draw key, sort and merge.
- `crates/sim-base/src/widget/registry/render_groups.rs` — which frames are groups; strata of the drawing bucket; which region draws a Cooldown part.
- `crates/sim-base/src/lua_api/state_raise.rs` — raise operation and raised value; `widget/registry` copies it.
- `crates/sim-frames/src/lua_api/frame/methods/misc/frame_level.rs` — `GetRaisedFrameLevel`, `Raise`, `Lower`.
- `src/iced_app/frame_collect.rs`, `hit_grid.rs`, `update_helpers.rs`, `update_runtime.rs` — flattened render-bucket rank drives hit order.
- `src/lua_api/frame/methods/button_anchor_hierarchy/hierarchy.rs` — `SetParent` invalidates stale owner groups and hit eligibility.

## Tests asserting this spec

- `crates/sim-gui/src/iced_app/render_strata_move_tests.rs` — no quads stay in the strata a subtree left.
- `tests/toplevel_render_groups.rs` — controlled native matrix, transitions, tooltip-owner independence and grouped visibility.
- `tests/tooltip_draw_order.rs` — pixels of center, texture and text in the stock `GameTooltip` and `ItemRefTooltip`.
- `tests/message_frame.rs` — message text between ARTWORK and OVERLAY textures.
- `a_press_brings_the_lower_of_two_overlapping_windows_to_the_front` (`sim-gui`, `mouse_tests.rs`).
- `tests/raised_value.rs` — raise target, strata skip, end of walk, no-op, `Lower`, construction and `SetParent` copy, strata change and show order.
- `tests/xml_render_groups.rs` — XML and Lua render-group flags, template inheritance and stock frames.
- `tests/spellbook.rs` — actual Blizzard panel and reproduced addon overlay render boundary.
- `src/lua_api/state_render_order_tests.rs` — key order, groups and merge; a very deep parent chain; merged lists after show, hide, reparent, strata change and raise against a full build.
- `src/lua_api/state_render_tests.rs` — raise, nested groups and show/hide boundaries.
- `tests/frame_level.rs` — existing ordinary Raise/Lower and raw-level behavior.
- `src/iced_app/render_hit_grid_tests.rs` — incremental reparenting retains render-consistent hit order without resize.

## Native evidence

The 2026-09-08 retail `12.1.0.69587` controlled capture at physical 1440-pixel display height (`/tmp/pi-unit-controls-native.lua`, archived ignored at `docs/local/private/probes/UnitFrameLayerProbe-controls-2026-09-08.lua`) classifies case 1 BLUE and cases 2–5 RED in created, panel-hide-show, and panel-raise screenshots (`/tmp/pi-native-control-pixels.json`). The created MEDIUM controls report raised `0`; after hide/show they report `33..37`, and after explicit Raise `38..42`; LOW parent and red controls remain `0`. These values are observed transition ordinals, not constants or global ordering keys.

## Verification

Independent affected coverage passed 48 library and 32 integration cases at `2d3693f30`, with one existing diagnostic ignored. After readability-only refactors, stable `ffc125710` passed formatting, `cargo check`, 10 affected library cases and 13 affected integration cases. Those 23 are intersecting rechecks, not additional distinct tests. See `/tmp/pi-toplevel-final-verification.md`.

Private actual-addon/SavedVariables proof `/tmp/pi-layering-fixed-fullscene.webp` and `/tmp/pi-layering-fixed-fullscene.json` shows the BetterBlizzFrames overlay behind SpellBook while raw state remains `HIGH`/level `2` versus `MEDIUM`/level `1`; colored spell icons remain visible and Clicked preserves tooltip spell ID `45524`. Independent verification inspected the images and confirmed the overlay remains visible/alpha 1 in the model and still emits its texture in the LOW owner bucket; it was not hidden. Readability findings were resolved and rechecked. Default binaries were rebuilt.

## Out of scope

No promotion of a group across strata, raw strata overrides, or vendor/addon changes. Fixed-strata getter discrepancies are not changed by this slice.
