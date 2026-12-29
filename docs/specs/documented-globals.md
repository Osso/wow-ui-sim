# Documented enums and constants

`Enum` of Retail 12.1.5, PTR and Forever follows the `Blizzard_APIDocumentationGenerated` files of the client. `Constants` follows the wowless capture of the client. `tools/gen_documented_globals.py` writes `documented_enums_shared.rs` and `documented_globals_<client>.rs` in `crates/sim-data-profile/data/`.

## What it must do

- [ ] Each documented enum has exactly the documented members, values and `Meta`, in the ordinary and the secure environment. `MaxValue` keeps the unsigned value of the documentation.
- [ ] A member that client Lua adds to a documented enum (`CooldownViewerCategory.HiddenActive`) is there after the login.
- [ ] No simulator code leaves another member or value in a documented enum at the end of the start-up.
- [ ] An enum without documentation stays as the shared tables give it. Seven of them (`CAPTURED_ENUMS` in the generator) follow the wowless capture of the client.
- [ ] The `Meta` values of the 64-bit flag enums `AccountStateLoadedFlags` and `CreateAllAccountData` are hexadecimal text of 16 digits, as their members.
- [ ] The six Discord ID enums and their `Meta` are hexadecimal text of 16 digits too; the documentation writes numbers.
- [ ] An enum that is in no capture, no documentation and no stock file of a client is absent.
- [ ] `LE_EXPANSION_LEVEL_PREVIOUS` and `NUM_LE_EXPANSION_LEVELS` follow the expansion of the client; `NUM_LE_UNIT_STATS` and the undelete results follow the capture.
- [ ] `Constants` has exactly the tables, members and values of the capture, in the ordinary and the secure environment. A name that the capture does not have is nil; a read makes no table.
- [ ] The documentation gives no constant: it writes 0 for a value that is not a literal, shows signed masks unsigned and gives some tables a name that the client does not have (`PetConsts_Camelot`).
- [ ] Clients without generated constants take `constants_values.lua`.

## Update

Run `python3 tools/gen_documented_globals.py --cache <blizzard-ui cache> --wowless <wowless checkout>` after a change of a Blizzard UI cache. The capture must be of the same patch as the cache. When the checkout has a later Retail patch, give the matching capture with `--retail-capture <folder>` (`build.yaml`, `globals.yaml`, `enums.yaml`).

## Implementation inventory

- `crates/sim-data-profile/src/lib.rs`: selects the data for the client.
- `src/lua_api/env_init/enums/documented.rs`: publishes the tables.

## Tests asserting this spec

- `tests/documented_globals.rs`
- `src/lua_api/env_init/enums/documented.rs`: every documented enum and every captured constant against the start-up
- `tests/secure_capsule.rs`: the state after the login

See [Classic enums](classic-enums.md) for Mists, Era and Anniversary.
