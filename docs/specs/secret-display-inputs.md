# Secret values in bars and texts

Add-ons cannot calculate with a [secret value](retail-secret-values.md), but they can show it. Retail, PTR and Forever.

## What it must do

- [ ] VERIFIED (`SimpleStatusBarAPIDocumentation.lua`, `SimpleFontStringAPIDocumentation.lua`: `SecretArguments = "AllowedWhenTainted"`): `StatusBar:SetValue`, `StatusBar:SetMinMaxValues`, `FontString:SetText` and `FontString:SetFormattedText` take secret values from every caller and mark the aspect `BarValue` or `Text`.
- [ ] VERIFIED (same files, `SecretReturnsForAspect`): `GetValue`, `GetMinMaxValues` and `GetInterpolatedValue` of a marked bar give an add-on a secret number. INFERRED: a caller that may read secrets gets the plain number, and the handlers `OnValueChanged` and `OnMinMaxChanged` get the secret one.
- [ ] VERIFIED (`AllowedWhenUntainted`): a Slider, a Button, an EditBox and a SimpleHTML refuse a secret of an add-on.
- [ ] `FontString:SetFormattedText` with a secret argument shows the full text.

## How it works

- `crates/sim-frames/src/lua_api/frame/methods/secret_origin.rs::read_display_input` reads the value for the widget without a change of the taint.
- `src/lua_api/frame/methods/widgets/slider.rs::read_bar_number`, `push_bar_number`; `text_attribute_event/text.rs::read_text_input`.

## Tests asserting this spec

- `tests/secret_display_inputs.rs`

## Known gaps (current cycle)

- [ ] `FontString:GetText` of a secret text raises an error for an add-on; the client gives a secret string.
- [ ] Textures, colors and alpha also take secrets from add-ons in the client; here they need a secure caller.
- [ ] UNKNOWN: whether a later public value removes the `BarValue` mark. Here it stays.
