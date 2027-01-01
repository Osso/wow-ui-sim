# Prototype dialog

`C_PrototypeDialog` exists on Retail, PTR and Forever. Mists and Era do not have it (INFERRED); Anniversary is UNKNOWN and follows Era.

## What it must do

- [ ] VERIFIED (clean room 649): the namespace has two functions, `EnsureRemoved(instanceID)` and `SelectOption(instanceID, optionIndex)`. After the argument check they do nothing: no return value, no event, no lookup.
- [ ] VERIFIED on Retail: `instanceID` is 0 to 4294967295 and `optionIndex` is 0 to 255, both cut to whole numbers. INFERRED: another argument raises the usage text.

## Implementation inventory

- `crates/sim-system/src/c_api/c_prototype_dialog.rs`

## Tests asserting this spec

- `tests/prototype_dialog.rs`

## Known gaps (current cycle)

- `DISPLAY_PROTOTYPE_DIALOG` (a number, a string or nil, an array of `{optionIndex, text}`) exists in the clients. UNKNOWN: what sends it. The simulator does not send it.
