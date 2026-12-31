# Forbidden-aspect scripted input and focus queries

This specification defines the existing six forbidden-aspect gates and the PTR-only scripted receiver methods used by SmartNavigation. It does not change method scope for other profiles.

## Source annotation evidence

Cached PTR `Blizzard_APIDocumentationGenerated` declarations establish these bindings for the original six gates:

- `SimpleButtonAPIDocumentation.lua:42-45` — `Button:Click` checks `ScriptedInput`.
- `SimpleEditBoxAPIDocumentation.lua:20-22`, `646-650`, and `668-670` — `EditBox:ClearFocus`, `SetCursorPosition`, and `SetFocus` check `ScriptedInput`.
- `SimpleEditBoxAPIDocumentation.lua:408-410` — `EditBox:HasFocus` checks `QueryFocus`.
- `SimpleScriptRegionAPIDocumentation.lua:469-471` — `Region:IsMouseMotionFocus` checks `QueryFocus`.

The same source does not annotate `Region:IsMouseOver`; no global focus query is included in this slice.

VERIFIED in pinned PTR build 70493: `SimpleScriptRegionAPIDocumentation.lua:106–126` declares `FocusEnter` and `FocusExit` with `fromMouseMotion` defaulting to `true`; lines 596–616 declare `MouseDown` and `MouseUp` with `button` defaulting to `LeftButton`. All four declarations mark the functions protected, disallow secret arguments, and check `ScriptedInput` on `self`. These declarations are not native runtime observations. Forever 1.60.1 has the same four declarations, so both clients use the same methods.

## What it must do

### Caller policy

- [x] Gates apply to tainted (addon) callers only; secure callers keep every operation. 12.1.0 notes: Forbidden Aspects "prevent addons from using certain functionality", and "addons are not allowed to call input-related APIs" / "addons cannot query" focus.
- [x] Reject a gated method when its receiver carries the relevant aspect.
- [x] Reject before any state mutation, click-depth transition, cursor change, focus-script callback, or click callback.
- [x] Preserve ordinary validation, return values, state changes, and callbacks for zero-mask receivers and receivers without the relevant aspect.

### `ScriptedInput`

- [x] Reject `Button:Click` before button state changes and `OnClick` runs.
- [x] Reject `EditBox:SetFocus` and `EditBox:ClearFocus` before focused-frame, per-frame focus, visual, or focus-script changes.
- [x] Reject `EditBox:SetCursorPosition` before cursor state changes.
- [x] Preserve physical GUI mouse clicking, edit-box click-to-focus, keyboard delivery, and their existing callbacks; this gate restricts only the annotated script methods.
- [x] Preserve unannotated text methods and their ordinary behavior.

### PTR SmartNavigation receivers

- [ ] INFERRED simulator contract: On the selected receiver, `FocusEnter` dispatches `OnEnter` and `FocusExit` dispatches `OnLeave`, using `true` when the caller omits `fromMouseMotion`.
- [ ] INFERRED simulator contract: `MouseDown` dispatches `OnMouseDown` and `MouseUp` dispatches `OnMouseUp`, passing the supplied button name or `LeftButton` when omitted.
- [ ] INFERRED simulator contract: Use the shared protected-call and `ScriptedInput` checks, and reject secret arguments before script dispatch.

### `QueryFocus`

- [x] Reject `EditBox:HasFocus` and `Region:IsMouseMotionFocus` before returning focus or hover state.
- [x] Leave global focus queries and `Region:IsMouseOver` unchanged because this slice has no local source annotation for them.

## Proof required

- [x] Focused tests demonstrate each annotated method rejects atomically, with observable state and callback non-mutation.
- [x] Focused tests demonstrate unaffected physical GUI mouse/keyboard paths and unannotated methods remain available.
- [x] Focused tests cover ordinary zero-mask controls.
- [x] Four earlier-12.0.7 focus/click controls pass with the changed runtime.

Seven retail tests cover the original six gates and actual GUI/keyboard input. Independent verification also passed formatting, retail checking, and PTR build for those gates. The earlier-profile build reports unused `CastInfoSnapshot.delay_time`; its regression status remains unestablished.

VERIFIED by source inspection: [`tests/ptr_smart_navigation.rs`](../../tests/ptr_smart_navigation.rs) loads the original PTR SmartNavigation addon and uses its global navigator with two buttons. The selection test exercises the missing `FocusEnter` call at `SmartNavigation.lua:664` and checks enter/leave callbacks when selection moves. The activation test exercises the missing `MouseDown` call at line 1510 and checks down/up callbacks for default left and explicit right activation. The disabled, blocked, and override cases test the navigator's Lua behavior, not native receiver restrictions.

## Out of scope

Hardware focus behavior, `OnClick` synthesis, native error wording and timing, secret handling beyond rejection by the four PTR receiver methods, VM/rilua changes, other forbidden aspects, global focus APIs, `IsMouseOver`, and text-method restrictions.
