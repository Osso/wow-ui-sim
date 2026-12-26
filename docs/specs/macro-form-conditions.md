# Macro conditions of forms and pages

`SecureCmdOptionParse` reads the state of the player for these conditions. The [vehicle conditions](macro-vehicle-ui-conditions.md) have their own page.

## What it must do

VERIFIED on Mists and Retail (clean room answer 292), INFERRED on the other clients: the rules of `stance`, `form` and `bonusbar`.

- [ ] `stance` and `form`: the index of the active form on the [stance bar](shapeshift-forms.md), 0 without one. Without a number: any form.
- [ ] `actionbar` and `bar`: the page of the main action bar.
- [ ] `bonusbar:N`: the player has a [bonus bar](shapeshift-forms.md) and its offset is N. `bonusbar:0` and `bonusbar` without a number are always false.
- [ ] `stealth` and `IsStealthed()`: the active form is Stealth or Shadow Dance, or the player has the buff Prowl.
- [ ] `UPDATE_STEALTH` is sent when `IsStealthed()` changes, after `UPDATE_SHAPESHIFT_FORM`. INFERRED from the API documentation.
- [ ] `/` separates the numbers of a condition. `actionbar` without a number is true.
- [ ] `no` before a condition gives the opposite answer, with the same numbers.

## Known gaps

- Vanish and Shadowmeld are not stealth.

## Tests

- `tests/cmd_option_form_conditions.rs`
- `tests/form_buffs.rs`
