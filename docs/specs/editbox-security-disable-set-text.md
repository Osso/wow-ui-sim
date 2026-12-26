# EditBox `SetSecurityDisableSetText`

VERIFIED on Retail 70688, PTR 70668, Mists 70631 and Forever 70707 (clean-room answer 266) unless marked otherwise. INFERRED on Era and Anniversary. Wrath has no such method (INFERRED): the simulator changes nothing there.

## What it must do

- [ ] The method and the XML attribute `securityDisableSetText="true"` set the flag on an EditBox. No Lua route clears it. A `false` XML value neither sets nor clears it.
- [ ] `SetText`, `SetNumber` and `Insert` from any Lua caller, secure or tainted, raise `<object>:<method>(): Call is illegal when disabled by security settings.`, with a `Lua Taint: <name>` line for a tainted caller. Equal text errors too.
- [ ] A blocked call keeps the text, queues no `OnTextChanged` and fires no `ADDON_ACTION_*` event. Argument errors and the secret-value check come first.
- [ ] Typed characters, native `C_LFGList` writers and `SetNumeric`, `SetNumericFullRange`, `SetAlphabeticOnly` and `SetPassword` are not blocked.
- [ ] A flagged multiline box gets no newline from Enter (INFERRED that the key is Enter).
- [ ] History recall does nothing on a flagged box. The simulator has history recall on Wrath only, so no code applies.

`securityDisablePaste="true"` sets the paste flag the same way; its effect is not modeled.

## Implementation inventory

- `src/lua_api/frame/methods/widgets/editbox/security.rs`: the error. Callers: `set_text`, `set_number`, `insert`.
- `Frame::editbox_rejects_lua_text`, `key_dispatch/recipients.rs::press_enter`, `globals/template/direct/editbox.rs`.

## Tests asserting this spec

- [security_disable_set_text.rs](../../tests/editbox_stub_family/security_disable_set_text.rs)
- [lfg_listing_requirements.rs](../../tests/lfg_listing_requirements.rs): creation fields that the original Group Finder flags.

## Known gaps

- UNKNOWN: `SetToDefaults` and `ClearText` on a flagged box. The simulator does not block them.
- The simulator has `SetFormattedText` and `SetTextToFit` on EditBox, which the client does not (VERIFIED). They use the `SetText` path, so a flagged box rejects them too (INFERRED simulator policy).
