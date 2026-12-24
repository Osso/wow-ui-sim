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
- [ ] `OnKeyDown` and `OnKeyUp` get the key alone (`A`, `ESCAPE`, `LCTRL`); the modifiers are read with `IsControlKeyDown` and the others, also while `OnKeyDown` runs. The vendor binding screens add the prefix themselves (`BindingUtil.lua:116-140`, Wrath `Blizzard_BindingUI.lua:241-249`), so a prefixed argument would give `CTRL-CTRL-A`. INFERRED from that code; no native evidence.
- [ ] Only the binding handler looks up the key with its modifiers (`CTRL-A`). The release is matched by the key alone, because a modifier can be released first.
- [ ] A character is a separate event. It goes to the EditBox that had the focus at the press, also when another recipient took the key (INFERRED). `OnKeyDown`, then `OnChar`, then `OnKeyUp` (INFERRED).

## Not modeled

- The client sorts by strata, a grouping, a second ordering field, then frame level. The grouping and the ordering field are UNKNOWN.
- `OnChar` reaches only the focused EditBox. The client selects and sorts the recipients of the character separately.
- The GUI sends no press for CTRL, SHIFT, ALT and META themselves.

## How it works

- `src/lua_api/key_dispatch/recipients.rs`: the list, the offers and the EditBox keys.
- `src/lua_api/globals/keybindings.rs`: `dispatch_key_binding_release` delivers the release from `PendingRelease`.

## Tests asserting this spec

- [key_recipients.rs](../../tests/key_recipients.rs)
- [key_dispatch.rs](../../tests/key_dispatch.rs)
- [keyboard.rs](../../tests/keyboard.rs)
- [behavior_quick_keybind_mode.rs](../../tests/blizzard_ui/blizzard_actionbar/behavior_quick_keybind_mode.rs)
