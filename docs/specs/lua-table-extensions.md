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

### `table.removemulti`

Source: answer 347 part 2a. VERIFIED for Retail, PTR, Forever and Mists; INFERRED for Era; Anniversary follows the wowless list. Wrath does not have it.

- [x] `removemulti(t [, pos [, count]])` returns the removed values one by one and moves the later values down. `pos` defaults to `#t`, `count` to 1; nil counts as missing.
- [x] Check the table, then both numbers, then the length. An empty table returns nothing for every number.
- [x] `pos < 1`, `count < 0`, `pos > #t` or `pos + count - 1 > #t` is the error `parameters out of bounds`. There is no clamp.
- [x] Numeric strings are numbers and fractions truncate toward zero. NaN, infinity and values outside int32 are the error `integer overflow attempting to store %f`.
- [x] The first write to a frozen table is the error `attempted to perform indexed assignment on a frozen table`. A call that writes nothing succeeds.
- [ ] The simulator does not put `file:line:` before errors of native functions.

### `tInvert`

- **VERIFIED (pinned Blizzard Lua, Retail 70688 / Forever 70707):** `Blizzard_SharedXMLBase/TableUtil.lua` defines `tInvert` in Lua. Clean-room item 7 found no C registration for it.
- **WOWLESS-ONLY / UNKNOWN:** The native pre-`TableUtil.lua` surface is not established. Do not treat the simulator's earlier bootstrap provision as a native signature or error contract.

### `table.wipe`

- [x] **VERIFIED (clean-room item 7, Retail 70688 / Forever 70707):** The C entry (`0x143ac9e90` / `0x143b21ea0`) raises standard `luaL_argerror` for argument #1, with reason `table expected, got <type>` (`no value` for omission, `nil` for explicit nil). The call frame controls the name and source prefix. The clean room found no independent native `wipe` or `tWipe` registration.
- [x] Clear every entry in place and return the input table. Wowless `data/test/table.wipe.lua` checks this successful path; it does not test argument errors.
- **INFERRED (PTR):** The simulator applies the item 7 `table.wipe` behavior to PTR; the verdict covers only Retail 70688 and Forever 70707.

### `table.count` on the classic clients

- [ ] **VERIFIED for Mists, INFERRED for Era and Anniversary (clean room 358):** Return three numbers: all non-nil entries, the entries with a whole-number key from 1 to 2147483647, and the highest such key. A value that is no table gives no result and no error.
- [ ] **VERIFIED for Mists, INFERRED for Era and Anniversary (clean room 358):** Nil or no argument is the error `bad argument #1 to '?' (Usage: local numTableNodes, numArrayNodes, maxArrayIndex = table.count(table))`, without a file and line.
- [ ] Wrath 3.3.5a has no `table.count` and no `table.create`. No stock Wrath file uses them.

### `table.create`

Source: corrected clean-room answers from Retail UI Decompilation session `623b7b8c-22b8-437c-8327-b9ed1c76b728` for Retail 12.1.5.70688 and Forever 1.60.1.70707. Labels describe native evidence, not simulator test results.

- [ ] **VERIFIED:** Check the array hint first. If absent or `nil`, including `table.create(nil, 2)`, report bad argument #1 with only `Usage: local table = table.create(arraySizeHint [, nodeSizeHint])` in parentheses.
- [ ] **VERIFIED:** An absent or `nil` node hint means zero. Both `table.create(n)` and `table.create(n, nil)` succeed for valid `n`.
- [ ] **VERIFIED:** For either hint, reject a non-number, NaN, either infinity, or a value outside the inclusive signed 32-bit range before truncation. Report the offending argument (#1 or #2) with the exact reason `outside of expected range -2147483648 to 2147483647 - Usage: local table = table.create(arraySizeHint [, nodeSizeHint])`.
- [ ] **VERIFIED:** Truncate each valid number toward zero, then clamp it to `[0, 1048576]`. Thus `-2^31` becomes zero, `2^30` and `2^31 - 1` become `1048576`, and `2^31` is an error.
- [ ] **VERIFIED:** After both hints pass, preallocate the array slots and round a positive node capacity up to a power of two. Return one fresh, empty, writable table.
- [ ] **INFERRED:** Render `bad argument #N to '?' (<reason>)` under `pcall(table.create, ...)` and `source:line: bad argument #N to 'create' (<reason>)` for a direct Lua call. Tests require the argument number and complete reason, not the name or prefix.
- **UNKNOWN:** Native numeric-string coercion and secret-value handling. Keep the existing signed-32 conversion and access rules.

#### Wowless corroboration

- **VERIFIED:** In `~/Repos/wowless` at `74352f0cca`, `data/products/wow/apis.yaml:42210-42221` and `data/products/wowf/apis.yaml:41876-41887` require `arraySizeHint` and give `nodeSizeHint` a default of `0`. `tools/gentest.lua:96,104-120` defines the signed range detail and treats a default as nilable.
- **VERIFIED:** Under `$HOME/.local/state/wow-ui-sim/handoff/wowless-challenge/AddOns/wow-iso/`, `WowlessChallengeData/namespaceapis.lua:1` sets `nilable` to `false` then `true` for `table.create`. `WowlessChallenge/generated.lua:156-174,190-197` checks the usage-only error for missing and explicit `nil` on argument #1. It skips both checks for #2, so it does not independently prove explicit `nil` succeeds there. Lines 144-148 and 175-184 check the same detail for infinity, NaN, `2^31`, and wrong types.
- **VERIFIED:** `~/Repos/wowless/data/test/table.create.lua:3-5,8-15` checks `(3)` (omitted node hint), `(3, 2)`, `(0, 0)`, fresh identity, and one empty table per call.

## How it works

- [Lua API](../lua-api.md)
- [Client profiles](client-profiles.md)

## Implementation inventory

- `crates/sim-combat/src/lua_api/globals/utility_system_spell/table_library.rs`: `table.create`, `table.getcountinfo` and the classic `table.count`. Not compiled for Wrath.
- `src/lua_api/globals/real/table_extensions.rs`: native table registrations and mixed-table/array operations.
- `crates/sim-system/src/lua_api/globals/real/table_remove_multi.rs`: `table.removemulti`, with its tests in `table_remove_multi_tests.rs`.
- `src/lua_api/globals/register.rs`: epoch-gated registration.
- `patch-tests/patch_12_1/table_extensions.rs`: observable PTR behavior.

## Tests asserting this spec

- `patch-tests/patch_12_1/table_extensions.rs`
- `tests/utility_api.rs` — `table.wipe` argument-error reason, in-place clearing, and returned identity.
- `tests/table_util.rs` — the classic `table.count` values and error.
- `tests/wowforever_table.rs` — no `table.count` and no `table.create` on Wrath.
- `tests/wowless_table_create.rs` — rejects `2^31` in either position.
- `tests/utility_api.rs` — argument numbers and exact reasons, validation order, signed bounds, fractions, numeric strings, allocated array and node sizes, and writable tables.
- `src/loader/tests/wow_api_globals/patch_12_1_5_table_count_info.rs` — required array hint, optional node hint, and fresh empty tables.
- `tests/wowforever_table.rs` — real Forever `TableUtil.lua` aliases and consumer mutations, plus earlier-profile exclusion. All eight exposed helpers are published by Forever 1.60.1.69913 `LuaTableExtensionsDocumentation.lua`; no native-conformance claim.

## Known gaps (current cycle)

- [ ] Full native table extension surface remains unmodeled outside startup-required functions.

## Out of scope

- Secret-value taint behavior: source documents it, but it is not yet modeled for generic table operations.
- Frozen-table semantics are scoped separately in [table freezing](table-freeze.md).
