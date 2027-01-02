# Explicit transmog set filters

`C_TransmogSets.GetSetsFilter` and `SetSetsFilter` retain explicitly written filter values. Pinned 12.0.0 contracts are recorded in `data/project/patch-api/sources/12.0.0-register.json`; implementation lives in `src/c_api/c_transmog_sets.rs`.

## What it must do

- [x] Retain explicit boolean writes for ordinary filter indices 1–4 independently, including repeated replacement.
- [x] Return one boolean for a stored filter and zero values from the setter.
- [x] Keep distinct environments independent in both directions.
- [x] WowForever publishes the same `C_TransmogSets` query surface as Retail and PTR: its pinned `TransmogSetsDocumentation.lua:231-491` declares `GetVariantSets`, `GetAvailableSets` and the filter calls, and original consumers call `C_TransmogSets.GetVariantSets` (`Blizzard_TransmogShared.lua:1045`).

Simulator policy: storage starts empty, and an unset getter returns zero values, consistent with the pinned may-return-nothing contract but not proof of native defaults. Numeric indices and strict boolean values are required. Native coercion, bounds and validation remain unproven; proof is restricted to explicitly written indices 1–4.

## Retail ordinary Wardrobe links

- [x] **INFERRED (R88h243):** A General chat `transmogset:` link selects the set's class, highlights its base row, and shows the named base or variant without a callback error. Numeric navigation continues to select the same records.
- **VERIFIED:** The Retail chat handler supplies a string (`Mainline/ItemRefHandlers.lua:131–134`); `Blizzard_APIDocumentationGenerated/TransmogSetsDocumentation.lua:70,167,199` declares the affected reads. Exact native coercion and notification timing remain UNKNOWN.
- `tests/ui_fix_69.rs` replays the original General-chat action. Appearance and custom-set links are separate routes.

## How it works

- [C API audit architecture](../wiki/systems/patch-api-audit-manifest.md)

## Implementation inventory

- `src/c_api/c_transmog_sets.rs`: merges getter/setter into the existing namespace.
- `src/c_api/mod.rs`, `src/c_api/registration.rs`: publication gated at `retail-12-0-0` or WowForever.
- `crates/sim-base/src/lua_api/state/sim_state.rs`, `src/lua_api/state.rs`: per-environment filter map and initialization.

## Tests asserting this spec

Three `transmog_sets_filter_*` tests at `4fb364410` reached RED 0/3: after explicit writes, the getter had the wrong type and the setter returned nonzero values. Runtime `5cded1d0b` passes 3/3 on retail 12.0.0 (exact-byte reuse), 12.0.5 and 12.0.7, with fmt/check/build/startup/readability PASS. Development ledger: `/tmp/transmog-sets-filter-development-ledger.json`; runtime proof: `/tmp/verify-transmog-sets-filter-ledger.json`. Final metadata proof at `870511b28` records 15,043 fresh hashes, zero stale, 101 renewals, eight additions, two credits, validator exit 0 and all 3,410 rows matching: `/tmp/verify-transmog-sets-filter-metadata-ledger.json`.

## Known gaps (current cycle)

- [ ] Native default/unset behavior, validation, ranges and coercion.
- [ ] Persistence, events, actual set filtering and loaded consumer execution.

## Out of scope

Default/reset APIs, filtering effects and security remain unchanged. Ordinary stored-state proof does not establish native behavior in those domains.
