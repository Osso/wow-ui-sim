# Nameplate hit-test inset configuration

The Retail `C_NamePlateManager` API stores four hit-test inset values for each `Enum.NamePlateType`. The simulator models this configuration, setter and getter; it does not model nameplate objects or world hit testing. The lane findings are in the [EllesmereUI startup investigation](../wiki/investigations/full-addon-startup-2026-10-10.md#nameplate-inset-contract-r88a-2026-11-13).

## What it must do

- [x] Publish `C_NamePlateManager.GetNamePlateHitTestInsets(type)` and `SetNamePlateHitTestInsets(type, left, right, top, bottom)` for Retail. The pinned local API documentation declares Friendly=0 and Enemy=1; its exact client build is UNKNOWN.
- [ ] Mists, Era and Anniversary publish the same four `C_NamePlateManager` functions and `C_NamePlate.GetNamePlateSize`; Wrath has none (VERIFIED: generated API documentation and wowless `apis.yaml` of the three clients). INFERRED: the argument rules and the inset scale of Retail apply there. The original unit frame calls `SetNamePlateSimplified` and `IsNamePlateUnitBehindCamera` (`Blizzard_NamePlateUnitFrame.lua:383,534`).
- [x] **VERIFIED (pinned local Retail API documentation; exact client build UNKNOWN):** Return four values in left/right/top/bottom order and keep each type's tuple separate.
- [x] **VERIFIED (Retail 12.1.5 build 70688):** The setter rejects a missing or nil type. For a non-nil type, failed numeric conversion selects type 0; successful conversion produces a signed 32-bit integer, and the parser accepts low-byte values 0 and 1. Values 256 and 257 therefore select Friendly and Enemy.
- [x] **VERIFIED (Retail 12.1.5 build 70688):** Each inset must pass the native number check, which accepts numbers and values accepted by the native numeric coercer. The setter converts each value to single precision, multiplies by `1/1024`, then by single-precision `0.8`, and stores the float.
- [x] **VERIFIED (Retail 12.1.5 build 70688):** A tainted caller is not rejected when no restriction-state pointer exists. The public setter must complete without a Lua error for ordinary inset numbers in this context.
- [x] **INFERRED (simulator policy):** Each type starts with `(0, 0, 0, 0)`. This is not a native-observed default.
- [x] Leave `C_NamePlate.GetNamePlateForUnit` nil and `GetNamePlates` empty. Do not create plate frames or clamp offsets against fabricated bounds.

## How it works

- [Lua API architecture](../wiki/systems/lua-api.md)
- [EllesmereUI startup investigation](../wiki/investigations/full-addon-startup-2026-10-10.md#nameplate-inset-contract-r88a-2026-11-13)

## Implementation inventory

- `src/c_api/c_nameplate_manager.rs`: per-type inset values, setter parsing, namespace registration, plate size, simplified units and the supplied behind-camera units.
- `src/c_api/mod.rs`, `src/c_api/registration.rs`: feature-gated API registration.
- `crates/sim-base/src/lua_api/state/sim_state.rs`, `src/lua_api/state.rs`: per-environment inset state and inferred zero default.

## Tests asserting this spec

- `tests/nameplate_hit_test_insets.rs::nameplate_hit_test_insets_store_scaled_values_per_type`
- `tests/nameplate_hit_test_insets.rs::nameplate_hit_test_insets_errors_preserve_configuration`
- `tests/nameplate_hit_test_insets.rs::retail_tainted_nameplate_hit_test_insets_succeeds_without_restriction_state`
- `tests/nameplate_hit_test_insets.rs::retail_nameplate_hit_test_insets_matches_native_input_parsing`
- `tests/classic_nameplate_manager.rs` (Mists, Era, Anniversary)
- `tests/p1200_rest_spell_plate.rs::p1200_rest_nameplate_size_roundtrip`

## Known gaps (current cycle)

- [ ] **VERIFIED (Retail 12.1.5 build 70688):** The `HasRestrictions` gate blocks only when source metadata and a restriction-state pointer exist and the permission is false; a blocked call reports a blocked action and returns zero Lua values. **UNKNOWN (Retail 12.1.5 build 70688):** The permission's meaning is not established. **UNKNOWN in simulator:** this restriction gate and its state are not modeled.
- [ ] **VERIFIED (Retail 12.1.5 build 70688):** Secret access depends on the argument mark, restriction-state pointer and mode. A clear mark or null pointer allows access; with a mark and pointer, mode 0 denies, mode 1 denies only for nonzero source metadata, and other modes allow. **VERIFIED (Retail 12.1.5 build 70688):** When the native `NotAllowed` gate denies an argument, its exact reason is `Usage: C_NamePlateManager.SetNamePlateHitTestInsets(type, left, right, top, bottom). Secret values are not allowed for this argument.` **UNKNOWN in simulator:** this conditional secret-argument policy is not modeled. Tests must not assert its denial.
- [ ] **VERIFIED (simulator code):** The setter returns zero Lua values on normal calls. **UNKNOWN (Retail 12.1.5 build 70688):** The native setter writes four fields before a pending-error check, but the path from that check to normal return is not established; simulator return-count parity is unverified.

## Out of scope

World hit testing, nameplate catalogs and bounds, a camera that supplies the behind-camera units, and an effect of the simplified and size settings. The documentation's clamping statement does not provide numeric bounds for a simulator model.
