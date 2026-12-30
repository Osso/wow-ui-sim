# Documented enums and constants

`Enum` of Retail 12.1.5, PTR and Forever follows the `Blizzard_APIDocumentationGenerated` files of the client. `Constants` follows the wowless capture of the client. `tools/gen_documented_globals.py` writes `documented_enums_shared.rs` and `documented_globals_<client>.rs` in `crates/sim-data-profile/data/`.

## What it must do

- [ ] Each documented enum has exactly the documented members, values and `Meta`, in the ordinary and the secure environment. `MaxValue` keeps the unsigned value of the documentation.
- [ ] A member that client Lua adds to a documented enum (`CooldownViewerCategory.HiddenActive`) is there after the login.
- [ ] No simulator code leaves another member or value in a documented enum at the end of the start-up.
- [ ] An enum without documentation stays as the shared tables give it. Seven of them (`CAPTURED_ENUMS` in the generator) follow the wowless capture of the client.
- [ ] `Enum` does not have a name at the start-up that no capture of the client has. Tables that stock Lua creates (`CooldownLayoutType`, `GuideFrameState`, `HousingCatalogEntrySubtype` and others) come only from that Lua. PTR `PlayerSwingType` stays: the client documents and reads it, and the capture is of a later build.
- [ ] 17 enums (`CharacterCreateType`, `VasQueueStatus`, `WarbandSceneAnimationEvent` and others) and their `Meta` tables exist only on the login and character screens; `UnitTokenType` and `ClientDebugAISpellReadyStatus` only in the game. This applies to the ordinary and the secure `Enum`, also after a change of the screen. Mists, Era and Anniversary: 14 enums, and `CurrencySource` in the game (Era and Anniversary: inferred from Mists). Wrath has all on both: native is unknown.
- [ ] The `Meta` values of the 64-bit flag enums `AccountStateLoadedFlags` and `CreateAllAccountData` are hexadecimal text of 16 digits, as their members.
- [ ] The six Discord ID enums and their `Meta` are hexadecimal text of 16 digits too; the documentation writes numbers.
- [ ] An enum that is in no capture, no documentation and no stock file of a client is absent.
- [ ] `LE_EXPANSION_LEVEL_PREVIOUS` and `NUM_LE_EXPANSION_LEVELS` follow the expansion of the client; `NUM_LE_UNIT_STATS` and the undelete results follow the capture.
- [ ] `Constants` has exactly the tables, members and values of the capture, in the ordinary and the secure environment. A name that the capture does not have is nil; a read makes no table.
- [ ] The documentation gives no constant: it writes 0 for a value that is not a literal, shows signed masks unsigned and gives some tables a name that the client does not have (`PetConsts_Camelot`).
- [ ] `LE_FRAME_TUTORIAL_*` and `NUM_LE_FRAME_TUTORIALS` are those of the capture of the client: 163 on Retail 12.1.5 and Forever, 167 on PTR, 58 on Mists, Era and Anniversary. Wrath has no capture; its native names are unknown.
- [ ] Clients without generated constants take `constants_values.lua`.

## Update

Run `python3 tools/gen_documented_globals.py --cache <blizzard-ui cache> --wowless <wowless checkout>` after a change of a Blizzard UI cache. The capture must be of the same patch as the cache. When the checkout has a later Retail patch, give the matching capture with `--retail-capture <folder>` (`build.yaml`, `globals.yaml`, `enums.yaml`).

## Implementation inventory

- `crates/sim-data-profile/src/lib.rs`: selects the data for the client.
- `src/lua_api/env_init/enums/documented.rs`: publishes the tables.
- `src/lua_api/globals/strings/string_data/frame_tutorials.rs`: the tutorial names of each client.

## Tests asserting this spec

- `tests/documented_globals.rs`
- `tests/enum_diff_coverage.rs`: the names that must be absent
- `src/lua_api/env_init/enums/documented.rs`: every documented enum and every captured constant against the start-up
- `src/lua_api/globals/strings/string_data/frame_tutorials.rs`: the tutorial names against the captures
- `tests/secure_capsule.rs`: the state after the login

See [Classic enums](classic-enums.md) for Mists, Era and Anniversary.
