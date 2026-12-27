# Number argument errors

The error text of a number argument of a client function. `src/c_api/number_argument.rs` makes it for each reader that has this rule.

VERIFIED on Retail, PTR, Forever and Mists (clean room answer 348). INFERRED on Era, Anniversary and Wrath.

## What it must do

- [ ] A number outside its limits gives `<reason> - <usage>`. The reason is `outside of expected range <low> to <high>`.
- [ ] The limits are -2147483648 to 2147483647 (int32), 0 to 4294967295 (uint32) and -3.402823e+38 to 3.402823e+38 (float; the digits are INFERRED).
- [ ] NaN and infinity give the range text in an integer reader and `must be a finite number - <usage>` in a float reader.
- [ ] A table, a boolean, a function and a text that is no number give the range text.
- [ ] A numeric text is a number (INFERRED).
- [ ] nil and a missing argument give the usage alone.
- [ ] A secret value that the caller must not use gives `<usage>. <secret reason>`. This test comes before the number test.
- [ ] A number that is no value of an enum gives the usage alone on Retail, PTR and Forever. Mists gives no error unless an answer for that function says so.
- [ ] The text is in `bad argument #<index> to '<function>' (<text>)`.

## Known gaps

- A direct call from Lua must put `<source>:<line>: ` before the text. The simulator does not do it.
- `CinematicStarted`, `SetCooldown`, `SetCooldownUNIX` and the table fields of the Forever talents have other texts. Their native texts are UNKNOWN.
- The index readers of `C_TooltipInfo`: an older answer says that a value that is no number takes the route of a missing one (the usage alone); answer 348 gives the range text. INFERRED: answer 348 holds here too; question 350 is open, also for `GetTotem`. Affected: `tests/tooltip_loot_item_index.rs`, `tests/tooltip_buyback_item_index.rs`, `tests/tooltip_loot_currency.rs`, `tests/tooltip_currency_r84.rs`.
- The elements of the group list of `GetGroupCurrencyInfo` have the text without the `bad argument` part (INFERRED).

## Tests asserting this spec

- `tests/number_argument_errors.rs`, `tests/number_ids.rs`, `tests/resistance_percent.rs`, `tests/tooltip_azerite_essence.rs`
