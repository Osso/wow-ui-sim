# Lua table extensions

Retail 12.1.5 exposes native `table` helpers that `Blizzard_SharedXMLBase/TableUtil.lua` aliases during startup. The simulator publishes the startup-required subset for the cumulative `retail-12-1-5` epoch and the distinct `client-wowforever` profile, without enabling a retail epoch for Forever.

## What it must do

- [x] `table.indexof` searches consecutive array indexes from 1 through the first nil and returns the first equal value or nil.
- [x] `table.contains`, `count`, and `isempty` inspect all non-nil entries, including hash keys and `false` values.
- [x] `table.keys` and `values` return arrays containing every key or value; result order is unspecified.
- [x] `table.removeunordered` replaces an indexed array value with the last value and shortens the array; omitted index selects the last value.
- [x] `table.removevalue` removes equal values from the array portion and returns the removal count.
- [ ] `table.create(arraySizeHint [, nodeSizeHint])` requires the first hint. An omitted or nil second hint defaults to zero. Validate both hints before allocating table storage. Reject nonnumeric, nonfinite and out-of-range values with the argument number and usage.
- [ ] Accept numbers and ordinary numeric strings in `[-2147483648, 2147483647]` before truncating toward zero. Preallocate positive capacities and use zero for negative hints. Return a new, empty, writable table.
- [ ] `getcountinfo` is documented but not startup-required by the current PTR 12.1.5 `TableUtil.lua` aliases.
- `table.freeze` and `isfrozen` have a separate [freezing contract](table-freeze.md), including earlier-retail API presence and PTR return arity.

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
- `tests/utility_api.rs` — missing and nil hints, range and type errors, and writable tables.
- `tests/wowforever_table.rs` — real Forever `TableUtil.lua` aliases and consumer mutations, plus earlier-profile exclusion. All eight exposed helpers are published by Forever 1.60.1.69913 `LuaTableExtensionsDocumentation.lua`; no native-conformance claim.

## Known gaps (current cycle)

- [ ] **VERIFIED:** Retail and Forever `LuaTableExtensionsDocumentation.lua` specify numeric hints and a zero node default. Both Wowless fixtures specify `int32` and allow nil for the node hint. **UNVERIFIED:** native coercion, negative hints, exact error text and allocation limits. The simulator preserves zero capacity for negative hints; the signed range is not a memory budget.
- [ ] Full native table extension surface remains unmodeled outside startup-required functions.

## Out of scope

- Secret-value taint behavior: source documents it, but it is not yet modeled for generic table operations.
- Frozen-table semantics are scoped separately in [table freezing](table-freeze.md).
