# Mists game error numbers

`UI_ERROR_MESSAGE` and `UI_INFO_MESSAGE` pass a game error number before the text. The original `UIErrorsFrame.lua` uses it as a table key.

## What it must do

- [ ] On Mists, each `LE_GAME_ERR_*` name that the vendor files read has the native number: the native row index plus one. VERIFIED: clean room requests 109 and 111, Mists 5.5.4.70631.
- [ ] `LE_GAME_ERR_VENDOR_REFUSE_SCRAPPABLE_AZERITE` is nil on Mists. VERIFIED: the client has no such error.
- [ ] The numbers stay the same after `Blizzard_EnvironmentCleanup`.

## Delivery

- VERIFIED: `LE_GAME_ERR_NEWTAXIPATH` (291) and `LE_GAME_ERR_SPELL_FAILED_NOTUNSHEATHED` (403) go out as `UI_INFO_MESSAGE`. `LE_GAME_ERR_SPELL_UNLEARNED_S` (419) is a system chat line only. The simulator sends none of the three.

## Gaps

- The other `LE_GAME_ERR_*` names of `missing_constants.lua` can have Retail numbers on Mists. No Mists vendor file reads them.
- UNKNOWN: whether Mists has `LE_GAME_ERR_OUT_OF_ESSENCE` and `LE_GAME_ERR_SPELL_FAILED_CANT_FLY_HERE`. The simulator does not publish them there.

## Implementation inventory

- `src/lua_api/globals/strings/string_data/mists_game_errors.rs`
- `src/lua_api/globals/enum_data/mists_constants.lua`

## Tests asserting this spec

- `src/loader/tests/wow_api_globals/startup_globals.rs`: `mists_game_errors_have_the_native_numbers`, `test_old_stack_power_lfg_and_cleanup_globals_exist_on_rilua_path`
