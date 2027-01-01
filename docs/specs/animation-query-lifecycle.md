# Animation query lifecycle

Ordinary simulator query behavior for `SimpleAnim` and `SimpleAnimGroup`, exercised through real playback and ticks. The pinned PTR register adds `QueryAnimationProgress` access checks to sixteen query occurrences; these tests do not establish that security contract or native WoW equivalence. See [event dispatch](../event-system.md).

## What it must do

- [ ] **VERIFIED (clean-room 265):** `IsPlaying`, `IsPaused`, `IsStopped` and `IsDone` of an animation read only its own state, and exactly one of them is true. An animation of an order that is not reached is stopped, also while the group plays. After a natural end the animations stay done; a fresh `Play` and each loop start set all of them to stopped at their start values. After `Play` of one animation in a group that does not play, it is playing and its values do not change. The getters of a group read the group.
- [x] Pausing freezes elapsed time. Restart and Stop reset elapsed/progress. VERIFIED (clean-room 136): without an atlas, `FlipBook` cuts its cells from the whole file, not from the `SetTexCoord` part; `GetTexCoord` returns the current cell; the last sampled cell stays after a stop, a hide and the end, and the first crop does not come back. VERIFIED (clean-room 157, grid `FlipBook` on a Texture with no other tex coord writer): the cell of a later order stays after `Stop` during or after that order, and while an earlier order of the next forward `Play` or `REPEAT` cycle plays; neither restores the first cell or the pre-`Play` coords. UNKNOWN: the frame at a cycle boundary. INFERRED: the same stays for an atlas. Simulator limit: explicit `FlipBook` frame sizes are not used. Stop does not dispatch `OnFinished`.
- [ ] Hiding the owner, its parent or the animated region does not stop, pause or finish a group, fires no script of it and removes no effect; `Play` on a hidden owner runs as usual. VERIFIED (clean-room 258: hide path of Frame on Retail and Mists, `Play` on Retail); INFERRED for the other clients. A Lua `OnHide` that calls `Stop` stops the group. The effects of a region that draws nothing ask for no new picture. The GUI steps a hidden group without `OnUpdate` only at its next loop, finish, `OnPlay` or `OnFinished` of an animation. Consumer: `tests/animation_group.rs`.
- [ ] A paused group runs only its own `OnUpdate`, not that of its animations, and the GUI keeps the frame rate for it. VERIFIED (clean-room 257).
- [ ] `Play` of a group with no animation does nothing: no script, `IsPlaying` stays false. When no animation has a target, `Play` calls its scripts and makes its one step; later frames do not step the group, so `IsPlaying` stays true and `OnFinished` does not fire until `Stop` or `Pause` and a new `Play` that finds a target. If one animation of any order has a target, the whole group plays. VERIFIED (clean-room 258); `Restart`, `Finish`, `Pause` and `Stop` of a group with no animation also do nothing (VERIFIED, clean-room 263). Consumer: `tests/animation_group.rs`.
- [x] `Finish` remains pending until a tick; completion callbacks observe settled state and fire once. Natural completion after restart also settles owner/child queries.
- [x] `Play(reverse, offset)` starts at the first order in the play direction and makes one step with the offset as its time, limited to 0..60 s. Reverse defaults to false. VERIFIED (clean-room 257 and 263). `SetPlaying(play)` has no direction argument (stock API documentation); VERIFIED (clean-room 526): it is `Play` forward without an offset, so a paused group goes on in its own direction; `SetPlaying(false)` is `Stop`. INFERRED: the speed multiplier scales the offset; stock `RuneFrame.lua` needs this.
- [x] Reverse playback and repeating loops update elapsed/progress while `IsReverse` and `GetLoopState` identify direction and configured loop mode. `Play` of a paused group ignores the direction argument (VERIFIED, clean-room 263). `Play` of a playing group makes no step and calls no script; in the same direction it does nothing (VERIFIED, clean-room 258). In the other direction it turns a group without a loop: the running order, the times and the states stay, and a finished animation of the running order draws the end of the new direction; a group with `REPEAT` or `BOUNCE` keeps its direction (VERIFIED, clean-room 526: Retail and Mists). The passed orders play again from their kept times. A pending `Finish` stays and does not allow a loop to turn. A turn inside an `OnPlay` counts for the first step of the outer `Play`, which keeps its own offset (VERIFIED, clean-room 526). Bounce callbacks observe direction changes at actual reached boundaries. The [current six-case checkpoint](#current-bounded-saved-execution--2026-10-13) covers these asserted simulator behaviors, not native geometry.
- [ ] **VERIFIED (clean-room 265):** `GetElapsed` of an animation is its time in its order with both delays. It is not limited: it keeps what the last step had too much, and is negative after a reverse end with such a rest. The effects and the time for the next order do not see that rest. Progress is limited to 0..1. A group step stores both progress values; the getters return them. After a natural end they stay at 1, or at 0 in reverse.
- [ ] **VERIFIED (clean-room 265):** in reverse each animation starts at its own total time, so the shortest animation of an order ends first; the backward leg of `BOUNCE` is the same.
- [x] **VERIFIED (clean-room 257):** smoothing curves, `p` = plain progress: `IN` `1 - cos(p*pi/2)`, `OUT` `sin(p*pi/2)`, `IN_OUT` and `OUT_IN` `0.5 - 0.5*cos(p*pi)`, `NONE` `p`. In reverse the same curve applies to the falling `p`.
- [x] **VERIFIED (clean-room 258):** every effect uses the smooth progress. `Alpha` and `FlipBook` write nothing in their start delay; the other types apply progress 0. A finished animation of a playing group applies 1, or 0 in reverse.
- [ ] A natural end forgets the stored alpha of the targets: the next `Play` restores the alpha that they have at that `Play`.
- [ ] **Wrath, INFERRED (answer 629 has no Wrath evidence):** `change` and `SetChange` of an `Alpha` add to the alpha that the target had at `Play`. The changes of passed orders add up; only the sum is limited to 0 and 1. The end and `Stop` give the alpha at `Play` back. `GetChange` returns the value. The other clients ignore `change` (VERIFIED Mists).
- [x] **VERIFIED (clean-room 257):** the group step calls the scripts, not the frame `OnUpdate` dispatch. Animations of the current order: store progress, then for each one `OnUpdate`, effect and, when it is done, its `OnFinished`. The next order or loop gets the rest of the frame if more than 0.0001 s remain; the animations of an order call `OnPlay` when it starts, in each loop. At the end of a loop the group calls `OnLoop` with `"FORWARD"` or `"REVERSE"`, the direction of the new loop, before that `OnPlay`. Then group `OnUpdate`, once, then the end of the group. An animation script gets the time that remained when its order started (0 to 60 s); a group script gets the frame time. The speed multiplier changes neither.
- [x] **VERIFIED (clean-room 257):** `Play` calls `OnPlay` of the group, `OnPlay` of the animations of the first order, and then makes one step with its offset as the elapsed time. An offset that covers the group ends it inside `Play`. `Play` after a pause makes the same step from the kept progress; before it, the group and every animation of the running order that is not started call `OnPlay`, also a finished one (VERIFIED, clean-room 263).
- [ ] The simulator draws the effects of an order after all its `OnUpdate` scripts, or before the first `OnFinished` script; the client does it after each animation.
- [ ] **VERIFIED (clean-room 263), `Pause`:** only on a playing group. The started animations of the running order call `OnPause` without an argument, then the group. No step and no effect write. A `Pause` inside a start script only sets the flag: no `OnPause`, and the order goes on but does not end until `Play`.
- [ ] **VERIFIED (clean-room 263), `Stop`:** only on a playing or paused group. Each animation that started since the last reset gets time 0 and calls `OnStop(requested)`, by order and then by creation; then the effects go and the group calls `OnStop(requested)`. `requested` is true for a Lua call and false for a stop of the client itself. A `Stop` inside a start script only leaves a request, which also blocks later calls until the group ends or starts from its beginning. INFERRED: that group plays on.
- [ ] **VERIFIED (clean-room 263), `Restart`:** `Stop` and then `Play` with the same arguments, also for a paused group.
- [ ] **VERIFIED (clean-room 263), methods of one animation:** `Pause` pauses the group. `Stop`, `Play` and `Restart` change only that animation and make no step; a stopped animation counts as done for its order.
- [ ] The simulator removes the effect of one stopped animation at the next effect write; the client does not remove it at the call.
- [ ] **VERIFIED (clean-room 267), an order that appears or disappears** (`SetParent`, `CreateAnimation`, `SetOrder`): the group keeps its running order as an index into the orders that have an animation and does not correct it. Thus the running animation goes on alone when it moves to the next order, an order can be skipped or never play, and in reverse a new lower order takes the place of the running one. When the index is past the last order, the group stops before the animation joins its new order; the scripts get false, the moved animation gets none.
- [ ] **VERIFIED (clean-room 267), an animation that joins the running order:** a stopped or finished one does not start and does not hold the order; a playing one goes on from its time; a paused one holds the order. In a later order each one that does not play calls `OnPlay` when the order starts, from its kept time. In a passed order it draws its end values, and its getters do not change.
- [ ] **VERIFIED (clean-room 267):** only a fresh `Play` and a loop start write the time of the animations. The start of an order and the setters of duration and delays do not.
- [ ] **VERIFIED (clean-room 267), `RemoveAnimations`:** a playing or paused group first stops, with false for each animation that started and for the group. The animations then have no parent, region parent or owner target and keep their values; `SetParent` puts them in a group again.
- [ ] **VERIFIED (clean-room 268):** the order of a new animation is 0. In XML an absent or empty `order` keeps the one of the template; a value outside 0..99 is limited and gives the warning `<name>: Invalid order value: <value>. Order must be between 1 and 100.` INFERRED: the warning comes once per element, and an animation without a name shows its type.
- [ ] UNKNOWN: `SetParent`, `SetOrder` or `RemoveAnimations` from a script inside the step of the group. Simulator limit: a playing group gets its steps while one of its animations has a target; in the client only a fresh `Play` adds targets.
- [ ] INFERRED: Wrath, Era and Anniversary follow the same order rules; clean-room 267 and 268 read Retail and Mists. When an animation leaves its order, Wrath keeps the sequence of the others.
- [ ] `Pause` and `IsPaused` of a Cooldown are methods of the Cooldown type only.
- [ ] `RadialProgress` and `TextureCoordTranslation` animations have no effect in the simulator.
- [ ] **VERIFIED (clean-room 265):** `IsDelaying` is false when the total time is about 0 (below 0.00000024); else it is true when the time is below `startDelay` or above `startDelay + duration`. The state and the direction do not count, so it is true in the end delay and for an animation with a start delay that has not started.

Requirements without a VERIFIED label are simulator-model requirements, not native lifecycle or smoothing claims.

## How it works

- [Frame/script data flow](../frame-data-flow.md)
- [Event and update dispatch](../event-system.md)

## Implementation inventory

- `src/lua_api/frame/methods/button_anchor_hierarchy/mod.rs`: shared FrameRef method registration; groups and animations share the names of the query methods.
- `src/lua_api/frame/methods/button_anchor_hierarchy/animations.rs`: state, elapsed and progress queries of a group or an animation.
- `crates/sim-frames/src/lua_api/frame/methods/button_anchor_hierarchy/animations/control.rs`: Play, Pause, Stop, Restart and Finish.
- `src/lua_api/frame/methods/button_anchor_hierarchy/animations/step.rs`: the step of a playing group and its scripts.
- `crates/sim-frames/src/lua_api/frame/methods/button_anchor_hierarchy/animations/runtime.rs`: progress, orders and Alpha/FlipBook effects.

## Tests asserting this spec

`tests/animation_query_lifecycle.rs`, `tests/animation_own_state.rs`, `tests/animation_on_update.rs` and `tests/animation_on_play.rs` (`FlipBook` cells: `tests/animation_transforms.rs`), reached through the existing `integration` Cargo target:

| Test | Queries/boundary |
|---|---|
| `owner_queries_follow_pause_resume_restart_and_stop` | Group/animation `IsPlaying`, `IsPaused`, `IsDone`; animation `IsStopped`, `GetElapsed`, `GetProgress`, `GetSmoothProgress`; group `GetElapsed`, `GetProgress`; paused ticks and independent owner |
| `pending_finish_queries_are_settled_before_callbacks` | Above state/progress queries plus group `IsPendingFinish`; explicit Finish and natural completion callback visibility |
| `reverse_and_repeat_queries_follow_playback_direction` | Group `IsReverse`, `GetLoopState`, elapsed/progress; child elapsed/progress across reverse and repeat |
| `bounce_loop_callback_observes_direction_change` | Loop/direction/state queries inside real `OnLoop` callbacks |
| `delayed_animation_queries_use_local_active_elapsed` | Animation `IsDelaying`, elapsed/progress/smooth progress; exact start-delay boundary and completion across start/end delays |
| `delaying_uses_order_start_and_longest_parallel_duration` | Earlier-order wait, parallel maximum including end delay, exact delay boundaries, own end delay, and reverse traversal |
| `animation_on_play::class_talent_sheen_uses_manual_synced_offsets` | Opens the real Class Talents panel; its XML-created sheen group starts through the original `OnShow` lifecycle at two manual-clock times and reports distinct elapsed positions |

Existing complementary coverage: `tests/animation_group_state.rs`, `tests/animation_group.rs` (explicit playing-group Stop callback state, visible cleanup, reentrant Play, error routing, and no OnFinished), and `tests/animation_anim.rs`.

The exact playing-Stop case is recorded in `/tmp/cross-version-animation-stop-proof.md`: targeted `gui,client-wrath` was RED 0/1 at `b8596d6dc`, then GREEN 1/1 at `af1b54f2b`. At `43025255d`, `animation_group_stop` obtains ordered group `OnStop` handlers, invokes each through `protected_lua_pcall_state`, and sends errors to `call_error_handler_state` after all modeled Stop state has settled. The error-path regression was RED 0/1 before correction; independent verification at `d6d7a9078` passes all 30 group, 13 group-state, and six lifecycle cases, including error routing and reentrant Play. Format/default-feature check pass; exact proof is `/tmp/cross-version-text-animation-proof.md`. No new Cargo target or API-publication absence assertions are needed.

At test commit `9bc06cfe2`, all five new tests and 59 existing tests passed under each of `client-ptr` and `client-retail`:

```text
cargo test --test integration --offline --no-default-features --features sound,gui,client-<profile> -- animation_anim:: animation_group:: animation_group_state:: animation_query_lifecycle:: --nocapture
```

Logs: `/tmp/animation-query-lifecycle-9bc06cfe2-{ptr,retail}.log`. Proof ledger: `/tmp/animation-query-lifecycle-ledger.json`.

Correction `23bdf9fe6` first reproduced two failures: the exact active-start boundary and an animation incorrectly delaying while an earlier order was still running. After correction, the same bounded suite above passed **65 tests per profile** (six lifecycle tests plus 59 existing animation tests). Logs: `/tmp/animation-delay-23bdf9fe6-{ptr,retail}.log`; RED: `/tmp/animation-delay-red.log`; ledger: `/tmp/animation-delay-proof-ledger.json`. No check, readability, artifact, or broad-suite gates were run.

## Current bounded saved execution — 2026-10-13

[Public packet](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/patch-api/evidence/voice-speak-for-me-active-2026-10-13/README.md) links the independent saved report: at `c81f10375`, exact `delaying_uses_order_start_and_longest_parallel_duration` **1 PASS / 0 FAIL, wait exit0** and exact `bounce_loop_callback_observes_direction_change` **1 PASS / 0 FAIL, wait exit0**. Ordered/parallel forward/reverse delay boundaries and paused omitted/explicit-false resume assertions are executed; bounce reaches two OnLoop callbacks with updates1.25 and1.0. These c81 two controls are historical and remain separate from the later six-case execution.

The [current six-case public packet](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/test-perf/evidence/animation-lifecycle-six-2026-10-13/README.md) owns exact sealed revision, execution counts, wait status, timing, diagnostics and retained-text gate; its [independent report](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/test-perf/evidence/animation-lifecycle-six-2026-10-13/independent/report.md) and [proof](https://github.com/Osso/wow-ui-sim/blob/183edc381/data/test-perf/evidence/animation-lifecycle-six-2026-10-13/independent/proof.json) establish the named cases passing together. Historical suites and frozen CCD remain unchanged. No current PTR, native, broad-suite, geometry, security, smoothing or parent acceptance is established.

## Known gaps (current cycle)

- [ ] Frozen `ccd526c6c` reproduces paused `Play(true)` retaining forward direction: after elapsed2.75 and delta1.25, observed3.0 versus expected1.5. Current producer distinguishes omitted direction from explicit true/false, keeps elapsed origin and commits requested direction; exact ordered-delay execution now passes. Added omitted/explicit-false assertions execute in that PASS, not frozen RED. Reverse/repeat now executes in the sealed a8 six-case PASS, independently inspected by3775. Check and full Blizzard startup remain pending for this scope; retention gate PENDING.
- [ ] Bounce fixture corrected second tick from0.5 to1.0: a one-second path at elapsed0.75/reverse after the first1.25 tick must cross zero to reach its second boundary. Frozen failure is the final post-tick assertion, not evidence of an OnLoop callback error or multi-boundary dispatch bug. No callback-dispatch redesign; corrected exact bounce runtime passes at `c81f10375`. All six lifecycle cases now pass together at sealed a8; independent3775 PASS. Retention gate and wider lifecycle acceptance remain pending.

- [x] Correct the reproduced double subtraction of start delay: group time `0.75` with start delay `0.5` now yields local elapsed/progress `0.25` and `IsDelaying() == false`. The getter derives time within the animation's order rather than reinterpreting clamped active elapsed.
- [x] The model root now commits playback/cache state, releases the simulation-state borrow, then dispatches existing resolved-group `OnPlay` handlers. This supports the unmodified Blizzard EncounterWarnings consumer; it does not change credit for these sixteen query rows or establish native callback/security semantics.
- [ ] Native owner-versus-child state, delay boundaries, smoothing, reverse/bounce geometry, and callback timing are not established by this model coverage. Unchanged Blizzard UI consumers source the explicit playing-group Stop callback, but no native execution probe establishes it; paused/inactive Stop, child-animation `OnStop`, natural finish, Pause, and other callbacks remain unverified.
- [x] Explicit playing-group Stop reports handler errors without aborting its caller; the post-correction regression passes in the independent 49-case animation batch.

## Out of scope

- `SetParent` and `CreateAnimation` mutation contracts: unchanged by this query correction.
- Forbidden-aspect, protected, taint, and secret enforcement: ordinary lifecycle tests do not exercise those boundaries.
- Audit manifest/checklist changes, broad suites, rendering proof, and final verification gates: separate work.
