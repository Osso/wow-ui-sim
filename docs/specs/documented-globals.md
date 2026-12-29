# Documented enums and constants

`Enum` and `Constants` of Retail 12.1.5, PTR and Forever follow the `Blizzard_APIDocumentationGenerated` files of the client. `tools/gen_documented_globals.py` writes `documented_enums_shared.rs` and `documented_globals_<client>.rs` in `crates/sim-data-profile/data/`.

## What it must do

- [ ] Each documented enum has exactly the documented members, values and `Meta`, in the ordinary and the secure environment. `MaxValue` keeps the unsigned value of the documentation.
- [ ] A member that client Lua adds to a documented enum (`CooldownViewerCategory.HiddenActive`) stays when the environment cleanup restore publishes the tables again.
- [ ] No simulator code leaves another member or value in a documented enum: not at the end of the start-up, and not after the cleanup restore.
- [ ] An enum without documentation stays as the shared tables give it.
- [ ] A documented constant that no other source gives is published. A constant that is already there stays: the documentation writes some signed values unsigned.
- [ ] The generator leaves out a constant without a proven value and prints its name. The documentation writes 0 for values that it cannot express, so a documented 0 counts only when the wowless capture also has 0.

## Known gaps

The value of 4 `HousingConsts` name lengths, 7 weapon subclass masks and 3 `InventoryConstants` bank values is not in the documentation.

## Update

Run `python3 tools/gen_documented_globals.py --cache <blizzard-ui cache> --wowless <wowless checkout>` after a change of a Blizzard UI cache.

## Implementation inventory

- `crates/sim-data-profile/src/lib.rs`: selects the data for the client.
- `src/lua_api/env_init/enums/documented.rs`: publishes the tables.

## Tests asserting this spec

- `tests/documented_globals.rs`
- `src/lua_api/env_init/enums/documented.rs`: every documented enum against the start-up and the restore

See [Classic enums](classic-enums.md) for Mists, Era and Anniversary.
