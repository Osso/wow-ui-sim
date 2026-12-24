# EditBox Enter

VERIFIED on Retail 12.1.5.70688 and Mists 5.5.4.70631 (clean-room answer 125).

## What it must do

- [ ] Enter in a focused multiline EditBox without an `OnEnterPressed` script inserts a newline at the cursor, before the key goes further.
- [ ] With an `OnEnterPressed` script, or in a single-line box, Enter types nothing.

## How it works

- `src/lua_api/key_dispatch.rs`: `insert_unhandled_newline`. The newline goes through the same path as typed text (`OnChar` for it is UNKNOWN natively).

## Tests asserting this spec

- [key_dispatch.rs](../../tests/key_dispatch.rs)
