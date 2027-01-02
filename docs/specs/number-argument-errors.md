# Number argument errors

The error text of a number argument of a client function. `src/c_api/number_argument.rs` makes it for each reader that has the usage text of its function. The limits and the conversion of text are in `crates/sim-lua-bridge/src/number.rs`, for these readers and for the shared reader `FromStack`.

VERIFIED on Retail, PTR, Forever and Mists (clean room answers 348 and 350). INFERRED on Era, Anniversary and Wrath.

## What it must do

- [ ] A number outside its limits gives `<reason> - <usage>`. The reason is `outside of expected range <low> to <high>`.
- [ ] The limits are -2147483648 to 2147483647 (int32), 0 to 4294967295 (uint32) -3.402823e+38 to 3.402823e+38 (float; the digits are INFERRED) and 0 to 9007199254740991 (an amount of money; answer 507, the text is INFERRED).
- [ ] NaN and infinity give the range text in an integer reader and `must be a finite number - <usage>` in a float reader.
- [ ] A table, a boolean, a function and a text that is no number give the range text.
- [ ] A numeric text is a number, as in Lua: `"7433"`, `" +7 "`, `"7433.9"`, hexadecimal, `"1e3"` (answer 492, VERIFIED for int32, INFERRED for the other types). An integer reader tests the range and then cuts the fraction toward zero.
- [ ] The shared reader (`FromStack` for `i32`, `u32`, `f32`) has the same conversion, limits and reasons. It does not know its function, so its text is `bad argument #<index> to '?' (<reason>)` without the usage.
- [ ] A `luaIndex` has the uint32 range. The reader subtracts 1 and then cuts the fraction (answer 492).
- [ ] A boolean has the truth of Lua: 0, `""` and a table are true. nil is an error for a required one and false for an optional one (answer 492; INFERRED for the optional ones of `GetQuestPartyProgress`, `GetQuestItem`, `GetQuestLogItem` and `GetHyperlink`).
- [ ] Each documented number of a `C_TooltipInfo` getter has the reader of its documented type (`GetOutfit`: uint32). VERIFIED for `GetAchievementByID`, INFERRED for the others. A classic `GameTooltip:Set...` method uses the same getter, so a negative index is an error there too (INFERRED).
- [ ] nil and a missing argument give the usage alone.
- [ ] A secret value that the caller must not use gives `<usage>. <secret reason>`. This test comes before the number test.
- [ ] A number that is no value of an enum gives the usage alone on Retail, PTR and Forever. Mists gives no error unless an answer for that function says so.
- [ ] An enum argument that is no number is 0. A number outside int32 and NaN give `integer overflow attempting to store <number>` without the `bad argument` part. VERIFIED on Retail, INFERRED on the other clients; the form of the number is INFERRED. Readers: the type of `CinematicStarted` (0 to 3) and the slot of `GetAzeriteEssenceSlot` (only the low byte counts).
- [ ] An element of a list has the number of passed arguments + 1, a field of an entry that number + 2 and `Current Field: [<field>], ` before its text (`ImportLoadout`, `GetGroupCurrencyInfo`). INFERRED on PTR and Forever.
- [ ] `<function>` has no namespace.
- [ ] The text is in `bad argument #<index> to '<function>' (<text>)`.

## Known gaps

- The shared reader gives `expected number, got nil at argument <index>` for nil, because it has no usage text. Its `f64` form has no range test and accepts NaN and infinity; its callers store doubles as well as client floats.
- The shared reader cuts a `luaIndex` without the subtraction. The result differs only for a number below 1.
- A direct call from Lua must put `<source>:<line>: ` before the text. The simulator does not do it.
- The table fields of `GetTalentInfo` on Forever have another text. Its native form is UNKNOWN.
- The name in the text is the one that the caller used: `pcall(f, {})` gives `?`. The simulator always gives the name of the function.

## Tests asserting this spec

- `tests/number_argument_errors.rs`, `tests/number_ids.rs`, `tests/resistance_percent.rs`, `tests/cooldown_widget.rs`, `tests/cinematic_summary.rs`, `tests/forever_trait_group_currency.rs`, `tests/tooltip_azerite_essence.rs`, `tests/tooltip_320_pet_journal.rs`, `tests/tooltip_326_consumers.rs`
