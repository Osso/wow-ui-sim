# Lua table extensions

Retail 12.1.5 exposes native `table` helpers that `Blizzard_SharedXMLBase/TableUtil.lua` aliases during startup. The simulator publishes the startup-required subset for the cumulative `retail-12-1-5` epoch and the distinct `client-wowforever` profile, without enabling a retail epoch for Forever.

## What it must do

- [x] `table.indexof` searches consecutive array indexes from 1 through the first nil and returns the first equal value or nil.
- [x] `table.contains`, `count`, and `isempty` inspect all non-nil entries, including hash keys and `false` values.
- [x] `table.keys` and `values` return arrays containing every key or value; result order is unspecified.
- [x] `table.removeunordered` replaces an indexed array value with the last value and shortens the array; omitted index selects the last value.
- [x] `table.removevalue` removes equal values from the array portion and returns the removal count.
- [ ] `getcountinfo` is documented but not startup-required by the current PTR 12.1.5 `TableUtil.lua` aliases.
- `table.freeze` and `isfrozen` have a separate [freezing contract](table-freeze.md), including earlier-retail API presence and PTR return arity.

### `table.create`

Source: Retail UI Decompilation session `623b7b8c-22b8-437c-8327-b9ed1c76b728`, clean-room answer `cleanroom-table-create.md` for Retail 12.1.5.70688 and Forever 1.60.1.70707. Native evidence takes precedence over the Wowless fixture. Labels describe native evidence, not simulator test results.

- [ ] **VERIFIED:** Process the array hint first, then the node hint. Either omitted or `nil` hint means zero, including the first. Reject a present nonnumber. **INFERRED:** Accept ordinary numeric strings and retain the existing range error for nonnumeric inputs.
- [ ] **VERIFIED:** Reject NaN and either infinity with `must be a finite number` before checking the range. Reject values outside the inclusive signed range with `outside of expected range -2147483648 to 2147483647` before truncation.
- [ ] **VERIFIED:** Truncate each valid number toward zero, then clamp it to `[0, 1048576]`. Thus `-2^31` becomes zero, `2^30` and `2^31 - 1` become `1048576`, and `2^31` is an error.
- [ ] **VERIFIED:** After both hints pass, preallocate the array slots and round a positive node capacity up to a power of two. Return one fresh, empty, writable table.
- [ ] **VERIFIED:** Join detail and usage with ` - `. **INFERRED:** Preserve the prefix and full composition `bad argument #N to '?' (<detail> - Usage: local table = table.create(arraySizeHint [, nodeSizeHint]))`.

## How it works

- [Lua API](../lua-api.md)
- [Client profiles](client-profiles.md)

## Implementation inventory

- `src/lua_api/globals/utility_system_spell/table_util.rs`: `table.create` hint validation and preallocation.
- `src/lua_api/globals/real/table_extensions.rs`: native table registrations and mixed-table/array operations.
- `src/lua_api/globals/register.rs`: epoch-gated registration.
- `patch-tests/patch_12_1/table_extensions.rs`: observable PTR behavior.

## Tests asserting this spec

- `patch-tests/patch_12_1/table_extensions.rs`
- `tests/wowless_table_create.rs` — rejects `2^31` in either position.
- `tests/utility_api.rs` — both hint positions, validation order, signed bounds, fractions, numeric strings, and writable tables.
- `src/loader/tests/wow_api_globals/patch_12_1_5_table_count_info.rs` — empty tables with omitted and explicit hints.
- `tests/wowforever_table.rs` — real Forever `TableUtil.lua` aliases and consumer mutations, plus earlier-profile exclusion. All eight exposed helpers are published by Forever 1.60.1.69913 `LuaTableExtensionsDocumentation.lua`; no native-conformance claim.

## Known gaps (current cycle)

- [ ] Full native table extension surface remains unmodeled outside startup-required functions.

## Out of scope

- Secret-value taint behavior: source documents it, but it is not yet modeled for generic table operations.
- Frozen-table semantics are scoped separately in [table freezing](table-freeze.md).
