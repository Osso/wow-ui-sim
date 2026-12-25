# Keys in a focused EditBox

VERIFIED on Retail 70688 and Mists 70631 (clean-room answers 125, 131 and 133) unless marked otherwise.

## What it must do

- [ ] A focused EditBox that the key reaches ([key recipients](key-recipients.md)) takes ENTER, ESCAPE and TAB: without a handler, and when the handler returns nothing, `false` or `true`. No binding runs, neither `OPENCHAT` nor `TOGGLEGAMEMENU`.
- [ ] The focus is checked before the handler only. `ClearFocus()` or `Hide()` in the handler does not release the key.
- [ ] The release of the key goes to the same EditBox: `OnKeyUp`, result ignored, only while it is visible and focused (clean-room answer 170). No binding runs on that release.
- [ ] SHIFT, CTRL and ALT, alone or together, change nothing for these keys: the same handler runs with `IsShiftKeyDown()` and the others true, the key and its release are taken, and no binding runs (answer 133).
- [ ] Without a focused EditBox, the binding of the key or of the combination runs.
- [ ] Enter in a multiline EditBox without an `OnEnterPressed` script inserts a newline at the cursor.
- [ ] With an `OnEnterPressed` script, or in a single-line box, Enter types nothing.
- [ ] A box that blocks Lua text ([SetSecurityDisableSetText](editbox-security-disable-set-text.md)) gets no newline.

## How it works

- `src/lua_api/key_dispatch.rs`: `with_named_modifiers` and the text editing. `key_dispatch/recipients.rs`: `offer_to_editbox`, `run_editbox_key`, `press_enter`. The newline goes through the same path as typed text (`OnChar` for it is UNKNOWN natively).

## Tests asserting this spec

- [key_dispatch.rs](../../tests/key_dispatch.rs)
- [keyboard.rs](../../tests/keyboard.rs)
- [blizzard_money_frame_loads.rs](../../tests/blizzard_money_frame_loads.rs): Shift-Tab through the vendor money input.
- [chat_enter_binding.rs](../../tests/chat_enter_binding.rs): the real chat editor and Escape.
