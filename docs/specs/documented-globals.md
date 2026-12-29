# Documented enums and constants

`Enum` and `Constants` of Retail 12.1.5, PTR and Forever follow the `Blizzard_APIDocumentationGenerated` files of the client. `tools/gen_documented_globals.py` writes `documented_enums_shared.rs` and `documented_globals_<client>.rs` in `crates/sim-data-profile/data/`.

## What it must do

- [ ] Each documented enum has exactly the documented members, values and `Meta`, in the ordinary and the secure environment. `MaxValue` keeps the unsigned value of the documentation.
- [ ] A member that client Lua adds to a documented enum (`CooldownViewerCategory.HiddenActive`) stays when the environment cleanup restore publishes the tables again.
- [ ] No simulator code leaves another member or value in a documented enum: not at the end of the start-up, and not after the cleanup restore.
- [ ] An enum without documentation stays as the shared tables give it. Seven of them (`CAPTURED_ENUMS` in the generator) follow the wowless capture of the client.
- [ ] The `Meta` values of the 64-bit flag enums `AccountStateLoadedFlags` and `CreateAllAccountData` are hexadecimal text of 16 digits, as their members.
- [ ] A documented constant that no other source gives is published. A constant that is already there stays: the documentation writes some signed values unsigned.
- [ ] A constant that the documentation cannot express comes from the wowless capture. The documentation writes 0 for some of them, so a documented 0 also takes the captured value. The generator leaves out a constant that neither source has and prints its name.

## Update

Run `python3 tools/gen_documented_globals.py --cache <blizzard-ui cache> --wowless <wowless checkout>` after a change of a Blizzard UI cache. The capture must be of the same patch as the cache. When the checkout has a later Retail patch, give the matching capture with `--retail-capture <folder>` (`build.yaml`, `globals.yaml`, `enums.yaml`).

## Implementation inventory

- `crates/sim-data-profile/src/lib.rs`: selects the data for the client.
- `src/lua_api/env_init/enums/documented.rs`: publishes the tables.

## Tests asserting this spec

- `tests/documented_globals.rs`
- `src/lua_api/env_init/enums/documented.rs`: every documented enum against the start-up and the restore

See [Classic enums](classic-enums.md) for Mists, Era and Anniversary.
