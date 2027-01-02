# Transmog custom-set CRUD

Bounded per-environment custom-set storage lives in `src/c_api/c_transmog_collection.rs`. Retail contracts come from `data/project/patch-api/sources/12.0.0-register.json`; Forever also documents this method group in `Blizzard_APIDocumentationGenerated/TransmogItemsDocumentation.lua`. See [C API architecture](../lua-api.md).

## What it must do

- [x] `NewCustomSet(name, icon, itemTransmogInfoList)` returns one generated numeric ID for accepted fixtures; distinct creations remain distinct.
- [x] `GetCustomSets()` returns a fresh array of numeric IDs. `GetCustomSetInfo(id)` returns name and numeric icon; `GetCustomSetItemTransmogInfoList(id)` returns a fresh array of fresh item tables.
- [x] `ModifyCustomSet(id, list)`, `RenameCustomSet(id, name)`, and `DeleteCustomSet(id)` return zero values and change only the selected record.
- [x] Copy appearanceID, secondaryAppearanceID and illusionID values on input and output; isolate environments.
- [x] Publish the documented group on Forever with the existing Retail model; Forever result shapes are VERIFIED from its docs and behavior is INFERRED from Retail.
- [ ] Simulator-generated `customset` chat links round-trip the ordered triples and open the Dressing Room. They do not use the ordinary `transmogset` route. The simulator payload is not the native base-86 format verified in R88h242.

Simulator policies: initially empty storage, monotonically generated IDs, owned copied values, integer-ID conversion matching existing transmog APIs. Parse the complete list before changing storage; malformed rows or missing numeric fields produce explicit errors. Missing lookup returns zero values, permitted by pinned mayreturnnothing; missing mutator IDs raise an explicit error. These policies do not establish native validation or defaults.

- [ ] VERIFIED (Retail 70688, R88h216): `ExtractTransmogIDList` selects hexadecimal for fields beginning immediately with `0x` or `0X`, otherwise decimal, and appends the low 32 bits. The v1 importer requires 17 returned entries. Preserve zero and negative weapon sentinels. `TransmogDocumentation.lua:26–38` declares the query; `Blizzard_TransmogShared.lua:304–326,360–399` defines the consuming format. INFERRED simulator policy: retain an empty array on any parse failure, including decimal overflow and hexadecimal values outside `u32`. Native malformed-input recovery is UNKNOWN.

## How it works

- [API subsystem](../lua-api.md)

## Implementation inventory

- `src/c_api/c_transmog_collection.rs`: owned records, item values and seven handlers.
- `src/c_api/mod.rs`: profile gates for Retail, Mists, Era, Anniversary and Forever.
- `crates/sim-base/src/lua_api/state/sim_state.rs`: per-environment model field.
- `src/lua_api/state.rs`: empty initialization.
- `crates/sim-housing/src/lua_api/globals/missing_surface/transmog_collection.rs`: adds handlers after existing functions on the same namespace table.

## Tests asserting this spec

`tests/c_namespace_noop_replacements.rs`: four `custom_set_crud_*` tests at `ef9bbe70c`; RED 0/4, initial `NewCustomSet` returning one nil. Runtime `df6264867` reached GREEN; `/tmp/verify-custom-set-crud-ledger.json` records 4/4 each on retail 12.0.0/12.0.5/12.0.7, reusing exact 12.0.0 bytes and running later profiles fresh. Final metadata proof at `2531a0e61` records 15,011 fresh hashes, zero stale, 86 renewals, 35 additions, seven credits, and validator exit 0 with all 3,410 rows matching. Error policies and missing-ID behavior are not covered by these four tests.

## Known gaps (current cycle)

Readability reported `read_items` length and local-`Vec` loop signals. Main reviewed them and rejected a mandatory refactor; this is not a clean-readability claim.

## Out of scope

Native validation, error policy, defaults, limits, events, persistence, and native chat payload compatibility remain unproven. Security and slot semantics remain outside the bounded fixtures. No category or unrelated transmog behavior changes; broad audit remains open and eight Mists AccountStore failures remain unresolved.
