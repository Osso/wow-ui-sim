# Visibility script dispatch

Runtime `Show`, `Hide`, and `SetShown` transitions in `src/lua_api/frame/methods/core_state/visibility.rs` must deliver installed intrinsic and normal visibility scripts. See the [event investigation](../wiki/investigations/synchronous-intrinsic-events.md) for the distinction between event delivery and the visibility-driven registration boundary.

## What it must do

- [x] Direct Frame `SetShown(true)` and `SetShown(false)` update local shown state.
- [x] Deliver intrinsic precall, normal, and intrinsic postcall bindings for each affected frame, in that order.
- [x] Preserve children-first traversal and exclude children whose own shown state is false. Ancestor hiding must not change a shown child's own shown state.
- [ ] A visibility change (`Show`, `Hide`, `SetShown`, an XML node, `SetParent`) first walks its frames: the shown children, then the raise of a toplevel frame that shows, then the frame. Each frame that has a function of this kind at that time gets an entry in one queue. The entries run after the walk, in order, without a test of the present state, and read the function when they run. A change made by a queued handler adds to the next batch. VERIFIED on Retail, Forever and Mists; on PTR VERIFIED for the queue and the late lookup, INFERRED for the rest (clean-room answers 475, Q7, and 476). ASSUMPTION on Era, Anniversary and Wrath: as Mists.
- [ ] One run of the queue has at most 12 batches. The entries that wait after it are lost without an error or a message; the shown states stay changed. The next run counts from the start. VERIFIED on Retail, PTR, Forever and Mists (answer 476, Q2).
- [ ] Simulator rule: an EditBox with auto-focus gets an OnShow entry also without a function, because it takes the focus after its OnShow.
- [ ] A handler error does not lose the rest of the queue. A simulator placeholder that a new frame replaces loses its waiting handlers.
- [x] Report handler errors through the existing error handler and continue remaining bindings and parent delivery.
- [x] Public `SetParent` dispatches child-first `OnHide`/`OnShow` when a shown frame's effective visibility changes with its parent, after the new parent and visibility are observable; locally hidden descendants receive nothing. It preserves each frame's local shown state, ignores unchanged effective visibility (including alpha-zero parents), and bounds handler-driven reparenting. A handler that already waits runs also after a redirect (VERIFIED on Retail, PTR, Forever and Mists, answer 476, Q1). Handler errors report through the existing path while parent delivery continues. Animation reparenting is unchanged.
- [ ] While a frame is created, a node (template or instance) that changes `hidden` sends OnShow or OnHide to the visible children of the earlier nodes, before the frame's OnLoad. The frame gets nothing at that point; if it is visible, it gets its own OnShow after OnLoad. A hidden ancestor delays OnShow until it is shown. VERIFIED on Mists and Retail (clean-room item 75). On Forever and PTR the steps for each node are VERIFIED and the sequences INFERRED. INFERRED on Era, Anniversary and Wrath, which have no native image. "Exactly once" and the case of a base template are VERIFIED on Retail and INFERRED on Mists: a child of a shown base under a hidden template gets OnShow, OnHide, and OnShow again if the instance is shown.
- [ ] `hidden="true"` over a shown template: the child gets OnLoad, OnShow and OnHide before the frame's OnLoad.
- [ ] INFERRED: a top-level XML frame without a parent is created without one. A hidden UIParent does not delay the OnShow of its children, and the frame gets no OnShow before its OnLoad.
- [ ] A child that the instance declares runs OnLoad and OnShow before the next child is created.
- [ ] `Hide()` and `Show()` in OnLoad send the normal transitions. The frame then gets its OnShow after OnLoad only if it is visible at that time (VERIFIED on Retail, INFERRED on Mists). UNKNOWN: the order of siblings in one transition.
- [ ] A frame that a queued handler creates runs its first OnShow at once after its OnLoad, inside `CreateFrame` and before the next entry. VERIFIED on Retail, Forever and Mists for the finish step, INFERRED for its use by `CreateFrame` (answer 476, Q4).
- [x] A native Forever AuraContainer configured under a hidden parent must register `UNIT_AURA` when that parent is shown, unregister when hidden, and consume repeated post-construction aura add/remove cycles across repeated parent visibility transitions.

- [ ] Every frame runs its visibility scripts under their [stored source](script-taint-source.md), not under the setter's taint. The existing combat write gate remains before dispatch.

These are engine script/lifecycle requirements, not guessed aura data. The visibility security boundary follows [protected attribute delegation](secure-attribute-delegation.md).

## How it works

- [Event system](../event-system.md)
- [Synchronous intrinsic-event investigation](../wiki/investigations/synchronous-intrinsic-events.md)

## Implementation inventory

- `src/lua_api/frame/methods/core_state/visibility.rs` — the walk and the runner, for every path.
- `crates/sim-base/src/lua_api/state/visibility_queue.rs` — the queue and its batch limit.
- `src/lua_api/frame/methods/button_anchor_hierarchy/hierarchy.rs` — public `SetParent` compares effective visibility across the validated hierarchy mutation before dispatch.
- `src/lua_api/script_helpers.rs` — existing precall/normal/postcall collection, reused unchanged.

## Tests asserting this spec

- `tests/frame_creation/visibility_scripts.rs::test_set_shown_boolean_transitions_update_frame_state` — direct `SetShown(true)`/`SetShown(false)` local shown-state assertions; 1 PASS before production repair and PASS in all seven final profiles, with no production setter change or native-parity claim.
- `tests/blizzard_restricted_addon_environment_loads.rs` — unchanged secure Show/Hide snippets from addon callers, combat denial, and addon-origin callback taint preservation.
- `tests/frame_creation/visibility_scripts.rs` — real XML intrinsic bindings, children-first ordering, hidden-child exclusion, reentrant hide, error continuation, and existing recursion/depth controls.
- `src/loader/tests/runtime_templates.rs` (`instance_shown_over_hidden_template_sends_child_on_show_once` and the tests after it) and `tests/classic_chat_button_frame.rs` — XML nodes that change the visibility of a template; the last one checks the `ChatFrame1ButtonFrame` layout on Mists, Era and Anniversary.
- `tests/methods_hierarchy.rs` — pure Lua public reparenting transitions, no-op and hidden-child controls, redirect, and handler-error continuation.
- `tests/forever_forbidden_consumers.rs` — real native container configured while its parent is hidden, followed by two show/add/remove/hide cycles and registration/assignment assertions.

## Proof

[Accepted independent unit2/boolean matrix](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/narrow-repairs-2026-10-09/integrated/unit2-green/final-report.md): direct boolean control passed before production repair (1 PASS), then in all seven profiles; visibility group passes 10/10 per profile (70/70). Each profile deliberately emits one `visibility precall failure` for error-continuation coverage; passing tests do not mean error-free test stderr. This does not close the protected/forbidden taint requirement or establish native parity.

At `9c223f8b7`, `frame_creation::visibility_scripts::` passes 9/9 and constructs synthetic bindings with explicit `Frame` templates after the earlier unknown-custom-frame-type fixture failure. `forever_forbidden_consumers::` passed 5/5 at `1582438c6`, including the real hidden-parent AuraContainer lifecycle; that unchanged proof remains valid after the synthetic-fixture-only correction. `/tmp/ellesmere-forever/visibility-gui-acceptance-ledger.json` records the unchanged addon completing all five existing interaction groups plus trusted aura paint, removal, and cleanup, with zero Lua-error lines during the 90-second run; exit 124 is expected teardown.

At `676cda72e`, `/tmp/cross-version-reparent-final-targeted.log` is GREEN 6/6 for public `SetParent`: child-first effective hide/show without local shown-state mutation; self-cycle rejection; descendant-cycle rejection; valid reparent/nil/same-parent child-count control; no-op/reentry final-hierarchy observation; and handler-error continuation to the parent binding. The source compiled in `/tmp/cross-version-reparent-final-build.log`. Independent verification after readability refactor `1fcdb52b2` passes six reparent cases, nine Show/Hide controls and four parent/alpha controls, plus format/check and the changed-function audit. Exact source and logs: `/tmp/cross-version-reparent-visibility-proof.md`.

The earlier RED ledger remains root-cause history: it observed a visible but unregistered container after `ReloadFrames`. Admin aura producers already used all-binding `fire_named_event_state`; `c6d970cf3` independently corrects only `FireEvent`/`A_Admin.FireEvent`.

## SetParent source reference

Wowless `wowless/modules/api.lua:106-126` compares old/new parent visibility around `DoSetParent` for a shown object and calls `UpdateVisible` on change. `wowless/modules/visibility.lua` visits shown children before the parent's script. This is source-reference evidence, not native-client verification.

## Out of scope

Vendor changes, explicit calls to native `UpdateEventRegistrations`, loader/template rewrites, and relaxing addon taint or secret-value restrictions. `precompiled::fire_onshow` already iterates all installed bindings; its named intrinsic fallback is unchanged because this lifetime failure occurs during recursive runtime visibility transitions.
