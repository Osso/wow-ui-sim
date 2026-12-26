# Macro conditions of forms and pages

`SecureCmdOptionParse` reads the state of the player for these conditions. The [vehicle conditions](macro-vehicle-ui-conditions.md) have their own page.

## What it must do

- [ ] `stance` and `form`: the index of the active form on the [stance bar](shapeshift-forms.md), 0 without one.
- [ ] `actionbar` and `bar`: the page of the main action bar.
- [ ] `bonusbar`: the bonus bar offset. INFERRED from the documentation.
- [ ] `stealth` and `IsStealthed()`: the active form is Stealth or Shadow Dance.
- [ ] `/` separates the numbers of a condition. Without a number, every value but 0 matches.
- [ ] `no` before a condition gives the opposite answer, with the same numbers.

## Known gaps

- No form changes the page or the bonus bar yet. Only a supplied bonus bar makes `bonusbar` true.
- Prowl is not a form of the stance bar, so it is not stealth.
- `UPDATE_STEALTH` is not sent. The state driver reads the conditions again for `UPDATE_SHAPESHIFT_FORM`.

## Tests

- `tests/cmd_option_form_conditions.rs`
