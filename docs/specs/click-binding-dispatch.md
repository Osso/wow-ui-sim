# Click binding dispatch

A key bound to the action `CLICK <button>:<mouseButton>` clicks the button with that global name. `SetBinding`, `SetOverrideBinding`, `SetBindingClick` and `SetOverrideBindingClick` make this action. The action format is VERIFIED by `Blizzard_ActionBar/Shared/ActionButton.lua:489`.

## What it must do

Clean-room answers 125 and 127 (Retail 70688, Mists 70631) VERIFY the edge, missing-button, colon, default-button, hidden and disabled rules. The other rules are **INFERRED**.

- [ ] The optional mouse button of both `SetBindingClick` functions defaults to `LeftButton`.
- [ ] Key down and key up click the button only when `RegisterForClicks` includes that edge, for any mouse button. Without a registration the button clicks on release. The mouse, unlike a binding, also needs the registered mouse button.
- [ ] `PreClick`, `OnClick` and `PostClick` receive the button, the mouse button and `down`; a `CheckButton` toggles. `SecureActionButton_OnClick` (`SecureTemplates.lua:805`) selects the edge it acts on.
- [ ] A hidden button clicks. A disabled button does not click or toggle. Direct `CheckButton:Click()` differs: it toggles a disabled CheckButton and runs no `OnClick`.
- [ ] The release looks the chord of the press up again, so it clicks the current binding of that chord ([binding lookup](key-recipients.md#binding-lookup), VERIFIED Retail and Mists, clean-room answer 173).
- [ ] A focused EditBox or a keyboard frame that consumes the key keeps it from the binding ([key recipients](key-recipients.md)).
- [ ] An operating-system repeat of a held key runs no binding, normal or `CLICK` (INFERRED, clean-room answer 127). Scripts, text input and cursor movement still repeat. The GUI reads the repeat flag of the key event.
- [ ] A click binding that names no existing button, or has no `:`, is accepted and unhandled: and no lower binding is tried. Keyboard frames get the key before the binding handler ([key recipients](key-recipients.md)). A frame that is not a Button or CheckButton counts as no button (INFERRED).

## Tests asserting this spec

- [click_binding_dispatch.rs](../../tests/click_binding_dispatch.rs)

## Implementation inventory

- `src/lua_api/globals/keybindings.rs`: action text, press and release.
- `src/lua_api/frame/methods/button_anchor_hierarchy/buttons.rs`: the click, shared with `Button:Click`.
- `src/widget/click_registration.rs`: the registered edges, shared with the mouse.
