# EditBox focus callbacks

Retail, PTR, Forever, Mists, Era and Anniversary have `GetCurrentKeyBoardFocus` (VERIFIED: wowless API lists of their products); no evidence was found for Wrath, which does not register it. INFERRED (Retail 12.1.5): `GetCurrentKeyBoardFocus()` returns the currently focused frame, or nil if there is none. The original `Blizzard_Game/Mainline/EventImplementation.lua:117-140` consumes it to clear focus on an outside left mouse down. No matching generated declaration was found; the native publication data lists the global. `retail_visible_ui_audit6::outside_click_releases_each_current_keyboard_focus` exercises two distinct edit boxes and the original global mouse handler. Native no-focus return arity remains UNKNOWN.

Lua-driven `EditBox:SetFocus` and `EditBox:ClearFocus` transitions, autoFocus, and visibility changes notify focus scripts. The implementation is in `src/lua_api/frame/methods/widgets/editbox.rs`; see [event dispatch](../event-system.md).

## What it must do

- [x] A new focus owner receives `OnEditFocusGained`; transfer sends `OnEditFocusLost` to the former owner before gaining the new owner. `HasFocus` reflects the committed transition inside callbacks.
- [x] Clearing the focus owner sends `OnEditFocusLost`; repeated `SetFocus`, `ClearFocus`, and clearing a non-owner send no callbacks.
- [x] When a loss callback redirects focus, the displaced requested owner receives no stale gained callback.
- [x] Dispatch normal scripts and `HookScript` callbacks; report handler errors and continue the transfer to the new owner's gained callback. Focus-loss hooks can clean up popups.

### Picture

- [x] An EditBox without regions or a backdrop draws only its text, selection and caret: no ground, no border, also with the focus. VERIFIED: the picture "New Send Mail" of the Retail client shows the parchment below the body and no border at "To:".

### Visibility

VERIFIED on Retail 12.1.5.70688 and Mists 5.5.4.70631; INFERRED on PTR, Wrath, Era, Anniversary and WoW Forever.

- [x] A focused widget that stops being visible releases the focus: `Hide`, `SetShown(false)`, a hidden ancestor, or `SetParent` under a hidden frame. `OnEditFocusLost` fires once.
- [x] `OnEditFocusLost` fires before `OnHide`; `HasFocus()` is false in both.
- [x] `SetFocus()` on an invisible widget does nothing: no focus, no event, no later focus on `Show`.
- [ ] An `autoFocus` edit box (the default) takes the focus when it becomes visible, by itself or with a parent, and only when no widget has it. `OnEditFocusGained` runs before the `OnShow` handlers of the change. The first child that can take the focus gets it; multi-line and zero size do not matter (clean room answer 628). Nothing restores an earlier focus on `Show`.
- [ ] A box that is created or loaded shown takes no focus. An XML node that shows a box from a hidden template can give it the focus before its own `autoFocus="false"` counts.
- [ ] A disabled box does not take the focus (VERIFIED on Retail, Forever and Mists).
- [x] `SetParent(nil)` keeps the focus: `IsVisible()` and `HasFocus()` stay true.
- [x] `SetUIVisibility` changes UIParent as `UIParent:Hide()` and `UIParent:Show()` do (clean room answer 546): the focus is released first, then the visible descendants run `OnHide` or `OnShow`, a child before its parent. A frame whose effective visibility does not change runs no script.

Simulator behavior without native evidence:

- [x] A `visibility` state driver and a roleset filter release the focus.
- [x] A handler cannot give the focus back to an invisible widget. A `Show` from `OnEditFocusLost` fires `OnShow` after the queued `OnHide`.

## How it works

- [Event system](../event-system.md)
- `release_invisible_focus` runs after each visibility or parentage change. It reads only the focused frame and its ancestors.

## Implementation inventory

- `src/lua_api/frame/methods/widgets/editbox.rs` — focus transitions, autoFocus, release of invisible focus and script dispatch.
- `src/lua_api/frame/methods/core_state/visibility.rs` — release on `Show`/`Hide` paths; `button_anchor_hierarchy/hierarchy.rs` on `SetParent`.
- `src/lua_api/script_helpers.rs` — ordered script bindings, protected calls, and error reporting.

## Tests asserting this spec

- `tests/widget_methods.rs` — transitions, no-ops, reentry, hook cleanup, and error reporting.
- `tests/editbox_hide_focus.rs` — visibility rules, reentry, and the original chat box followed by a key binding.

## Known gaps (current cycle)

- [ ] Native callback order on a focus transfer and reentrant focus or visibility changes are not verified.
- [ ] When the old owner's `OnEditFocusLost` hides the new owner during a transfer, the new owner gets `OnEditFocusLost` without `OnEditFocusGained`.
- [ ] When an ancestor hides, or the box moves under a hidden frame, and `OnEditFocusLost` hides the box itself (classic chat style), the box's `OnHide` does not run.

## Out of scope

Mouse-driven focus dispatch and vendor Lua changes are unchanged.
