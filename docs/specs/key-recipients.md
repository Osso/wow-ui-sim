# Who gets a key press

VERIFIED on Retail and Mists (clean-room answer 170) unless marked otherwise. The same rules on Era, Anniversary, PTR and Forever, and on the Glue screens, are INFERRED. Wrath is UNKNOWN and uses the same rules.

## What it must do

- [ ] One sorted list per key press: the focused EditBox, the keyboard frames and the binding handler. The focus gives no first place.
- [ ] Higher strata first, then higher frame level. The binding handler has strata zero and is last. Equal frames go in draw order, the top one first (INFERRED).
- [ ] A frame is in the list only when it is visible, has `EnableKeyboard(true)` and has an `OnKeyDown` or `OnKeyUp` script. A frame with `OnKeyUp` only takes the press too.
- [ ] An EditBox is in the list only while it has the focus (INFERRED).
- [ ] The recipients get the press one after another until one consumes it. Consuming is the default.
- [ ] The key goes on when `OnKeyDown` returns boolean `true`, or when the frame propagates. The propagation flag is read after `OnKeyDown`.
- [ ] Escape uses the same list. A focused EditBox runs `OnKeyDown`; when that does not forward the key, it runs `OnEscapePressed` and consumes it.
- [ ] The release goes to the recipient that consumed the press: `OnKeyUp` of the frame, or the up call of the binding. A frame that forwarded the key gets no release.
- [ ] `OnKeyUp` of an EditBox runs only while it is visible and focused. No binding runs instead.
- [ ] `OnKeyDown` and `OnKeyUp` get the key alone (`A`, `ESCAPE`, `LCTRL`); the modifiers are read with `IsControlKeyDown` and the others, also while `OnKeyDown` runs (VERIFIED Retail and Mists, clean-room answer 173). The vendor binding screens add the prefix themselves (`BindingUtil.lua:116-140`).

## Modifier keys

- [ ] A modifier key is a key press: `LSHIFT`, `RSHIFT`, `LCTRL`, `RCTRL`, `LALT`, `RALT`, `LMETA`, `RMETA`. Its modifier changes before the dispatch (VERIFIED, answer 173). The modifier stays while the other side is held.
- [ ] `MODIFIER_STATE_CHANGED(key, down)` fires once for each press and release, with `down` 1 or 0; a repeat fires nothing. It fires before `OnKeyDown` and `OnKeyUp` (INFERRED).
- [ ] A vendor binding screen does not take a modifier alone as a binding (`IsKeyPressIgnoredForBinding`, `BindingUtil.lua:90`).

## Binding lookup

VERIFIED on Retail and Mists (answer 173).

- [ ] Only the binding handler looks up the key with its modifiers. It tries every subset of the held modifiers, the largest first; among one size SHIFT, then CTRL, then ALT. For three: `ALT-CTRL-SHIFT-W`, `CTRL-SHIFT-W`, `ALT-SHIFT-W`, `ALT-CTRL-W`, `SHIFT-W`, `CTRL-W`, `ALT-W`, `W`.
- [ ] Each subset is tried with the sides (`LCTRL-LSHIFT-W`), then without (`CTRL-SHIFT-W`). With both sides held the left one names it (INFERRED).
- [ ] For each chord the override binding comes before the normal binding. The first action that can run wins; a click binding that names no button cannot.
- [ ] The press keeps its chord. The release looks that chord up again, so it can find another action.
- [ ] The order of the modifiers in a bound key does not matter (`CTRL-ALT-X` is `ALT-CTRL-X`; INFERRED).
- [ ] A modifier key does not count its own modifier: LSHIFT looks up `LSHIFT` (INFERRED).
- [ ] META is no part of a chord (INFERRED).
- [ ] A character is a separate event. It goes to the EditBox that had the focus at the press, also when another recipient took the key (INFERRED). `OnKeyDown`, then `OnChar`, then `OnKeyUp` (INFERRED).

## Mouse buttons

VERIFIED: the names, and that `BUTTON1` and `BUTTON2` are not for bindings (`Blizzard_SharedXML/BindingUtil.lua:24-37`). The rest is INFERRED.

- [ ] A press of the middle button, button 4 or button 5 that no frame takes runs the binding of `BUTTON3`, `BUTTON4` or `BUTTON5`, with the same lookup of the held modifiers (`SHIFT-BUTTON3`).
- [ ] No keyboard frame and no EditBox gets this press.
- [ ] The release goes to the binding that the press ran, also over a frame or outside the window.
- [ ] A press that a frame takes runs no binding, also when the frame has no click for that button.
- [ ] Ctrl+Shift+middle click on a frame is for the inspector of the simulator; on the world it runs `CTRL-SHIFT-BUTTON3`.
- [ ] A wheel step that no frame takes runs `MOUSEWHEELUP` or `MOUSEWHEELDOWN`, the press and at once the release, with the same lookup (the names are VERIFIED: `Blizzard_Settings_Shared/Blizzard_Keybindings.lua:15`). A frame under the pointer without an `OnMouseWheel` handler on its parent chain does not take the step.

## Not modeled

- Small steps of a touchpad are not added up; each one runs the wheel binding.
- The default bindings have none for the wheel (camera zoom).
- The client sorts by strata, a grouping, a second ordering field, then frame level. The grouping and the ordering field are UNKNOWN.
- `OnChar` reaches only the focused EditBox. The client selects and sorts the recipients of the character separately.
- The GUI sends no press for AltGraph.
- A key whose release the window never gets, for example ALT with ALT-TAB, stays in the held keys until it is pressed and released again.
- The default bindings have no SHIFT, CTRL or ALT variants of their own, so those chords fall back to the plain action. The client binds some of them (for example `SHIFT-1`).
- The mouseover-casting modifier path, which can change the lookup, is not modeled.

## How it works

- `src/lua_api/key_dispatch/recipients.rs`: the list, the offers and the EditBox keys.
- `crates/sim-base/src/lua_api/sim_substates/chords.rs`: the chord of a press and the lookup order.
- `src/lua_api/globals/keybindings.rs`: `dispatch_key_binding_release` delivers the release from `PendingRelease`.

## Tests asserting this spec

- [key_recipients.rs](../../tests/key_recipients.rs)
- [key_dispatch.rs](../../tests/key_dispatch.rs)
- [keyboard.rs](../../tests/keyboard.rs)
- [behavior_quick_keybind_mode.rs](../../tests/blizzard_ui/blizzard_actionbar/behavior_quick_keybind_mode.rs)
