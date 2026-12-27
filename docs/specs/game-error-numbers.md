# Game error numbers

`UI_ERROR_MESSAGE` and `UI_INFO_MESSAGE` pass a game error number before the text. The original `UIErrorsFrame.lua` uses it as a table key. Each client numbers its errors differently.

## What it must do

- [ ] Each client publishes the `LE_GAME_ERR_*` names and numbers of its own build, and no other `LE_GAME_ERR_*` name. Wrath is the exception (see Gaps).
- [ ] The numbers stay the same after `Blizzard_EnvironmentCleanup`.
- [ ] Retail also publishes all of them to the secure environment. VERIFIED: clean room R88ac.ac3, Retail 12.1.5.70688.

## Sources

The source is `data/products/<product>/globals.yaml` of wowless. Each table file records its build, wowless commit and sha256. `python3 tools/gen_game_error_constants.py --wowless DIR` writes the tables. Do not edit them.

| Client | Product | Source build | UI data pin | Names | Native check |
|--------|---------|--------------|-------------|-------|--------------|
| Retail | `wow` | 12.1.5.70783 | 12.1.5.70783 | 1245 | VERIFIED: all names and their order equal the 70688 registration list |
| PTR | `wowt` | 12.1.7.71238 | 12.1.7.70493 | 1257 | UNKNOWN |
| Forever | `wowf` | 1.60.1.71427 | 1.60.1.70707 | 1253 | VERIFIED for 13 message rows (R88h225, 70707) |
| Mists | `wow_classic` | 5.5.4.71317 | 5.5.4.70268 and 5.5.4.70631 | 1178 | VERIFIED for the names that the vendor files read (requests 109 and 111) |
| Era, Anniversary | `wow_classic_era` | 1.15.9.71313 | 1.15.9.70003 and 1.15.9.70576 | 1178 | UNKNOWN |

VERIFIED: the wowless history has each PTR, Mists and Era pin build, and its names and numbers equal the source table. INFERRED (Forever): the history does not have 70707; builds 70532 and 70790 equal the source table.

## Delivery

- VERIFIED (Mists): `LE_GAME_ERR_NEWTAXIPATH` and `LE_GAME_ERR_SPELL_FAILED_NOTUNSHEATHED` go out as `UI_INFO_MESSAGE`. `LE_GAME_ERR_SPELL_UNLEARNED_S` is a system chat line only. The simulator sends none of the three.

- [ ] The text of an error that the client raises itself is the row of its GlobalStrings table. This is also so for a row whose flags keep it out of the Lua globals, as `ERR_MOUNT_NO_MOUNTS` (Flags 0) on Mists. INFERRED: a Lua program that changes the global does not change the text.

- [ ] The Era and Anniversary tables have the number `LE_GAME_ERR_MOUNT_NO_MOUNTS` but no row `ERR_MOUNT_NO_MOUNTS`. The simulator sends no message for it there. INFERRED: without a text the client shows nothing.

## Gaps

- Wrath has no table of its own here, so its text is the Lua global, which comes from the `GlobalStrings.lua` of the client.
- Errors that do not use `dispatch_named_game_error` or `client_string` still read the Lua global: `c_taxi_map`, `legacy_auction/trade`, `classic_pet_stable`, `petition`, `c_equipment_set/carried_relocation` and the Wrath files.

- Wrath has no source. It keeps the old list (`enum_data/wrath_game_errors.lua` and `GAME_ERROR_STRINGS`), and its numbers can be wrong.

## Implementation inventory

- `tools/gen_game_error_constants.py`
- `src/lua_api/globals/strings/string_data/game_errors/`
- `src/lua_api/globals/real/game_message_info.rs`: Forever message rows
- `src/lua_api/globals/strings/mod.rs`: `client_string`, the text of an error

## Tests asserting this spec

- `tests/mount_summon.rs`: `the_journal_refuses_a_mount_with_an_error_only`, `a_changed_global_does_not_change_the_error_of_the_client`
- `tests/vanilla_mount_errors.rs`
- `src/loader/tests/wow_api_globals/startup_globals.rs`: `*_game_errors_have_the_*_numbers`, `test_old_stack_power_lfg_and_cleanup_globals_exist_on_rilua_path`
- `tests/secureenv_isolation.rs`: `retail_r88ac_verified_game_numbers_are_published_to_secureenv`
