# Store API availability

`C_StorePublic.IsEnabled()` and `C_CatalogShop.IsShop2Enabled()` report the two store availability inputs used by the shipped GameMenu. This contract covers PTR 12.1.7 and the limited Retail 12.1.5 comparison in R38, plus the narrow Forever 1.60.1 `IsEnabled` contract in R87 (tracker lt-6cee). See the [state model](../wiki/systems/store-api-availability.md).

## What it must do

### API values

- [x] VERIFIED: `C_StorePublic.IsEnabled()` takes no arguments and returns exactly one boolean from the hidden server-mirrored `bpayStoreEnable` value. Its built-in default is `false`.
- [x] VERIFIED: `C_CatalogShop.IsShop2Enabled()` returns exactly one boolean from the independent hidden server-mirrored `shop2Enabled` value. Its built-in default is `true`; no dependency on `bpayStoreEnable` is allowed.
- [x] VERIFIED: `C_CVar.GetCVar` refuses both hidden values. The exact Lua result shape is INFERRED and is not asserted; global `GetCVar` parity is UNKNOWN.

### Updates and GameMenu

- [x] VERIFIED: a changed `bpayStoreEnable` value fires one `STORE_STATUS_CHANGED` event with no payload and no `CVAR_UPDATE`.
- [x] VERIFIED: a `shop2Enabled` change on an initialized path fires no Lua event and no `CVAR_UPDATE`. First-use event behavior is UNKNOWN.
- [x] VERIFIED source behavior: PTR 12.1.7 uses an AND gate for the GameMenu Store button; Retail 12.1.5 uses an OR gate. INFERRED: the built-in `(false, true)` values hide the button on PTR and show it on Retail.
- [x] Do not assert real-account server values, a `shop2Enabled` first-use event result, or 70493 behavior. The 70493 image was not available for R38.

## How it works

- [Host state, registration and event routing](../wiki/systems/store-api-availability.md).

## Implementation inventory

- `crates/sim-base/src/cvars.rs`: hidden per-environment server-mirror values and PTR/Retail defaults.
- `src/c_api/store_public_eligibility.rs`: `C_StorePublic.IsEnabled()` registration and query.
- `crates/sim-housing/src/c_api/c_catalog_shop.rs`: `C_CatalogShop.IsShop2Enabled()` registration and query.
- `src/lua_api/env_events.rs`: host input updates and `STORE_STATUS_CHANGED` delivery.
- `src/c_api/ptr_i4_game_rules.rs`: PTR RewardsShop gate reads the same `bpayStoreEnable` input.

## Tests asserting this spec

- `tests/game_menu.rs`: API defaults/shape, profile-specific inferred button visibility, bpay event behavior, hidden CVar non-exposure, and Shop 2 versus legacy Store consumers.
- `tests/ptr_rewards_shop.rs`: shared PTR `bpayStoreEnable` input behavior.
- `tests/catalog_shop.rs`: `a_classic_shop_has_no_products` (closed Shop 2 on Mists, Era and Anniversary).

## Known gaps (current cycle)

- [ ] `GetAllCommands` excludes hidden mirror vars: Retail INFERRED (R77: 0x40 filter, VERIFIED registration flags); PTR UNKNOWN.
- [ ] Verify 70493 behavior; R38 evidence covers PTR 70668 and a limited Retail 70688 comparison.
- [ ] Verify the exact Lua result shape of `C_CVar.GetCVar` for these hidden variables.
- [ ] Verify whether a `shop2Enabled` change fires an event on a first-use, uninitialized path.
- [ ] Verify real-account server values; R38 establishes built-in defaults only.

## Out of scope

Purchase transactions, account entitlements, server message transport, and legacy global `GetCVar` parity are not modeled by this contract.

## Forever IsEnabled (R87, lt-6cee)

- VERIFIED: Forever `C_StorePublic.IsEnabled()` reads only the server-mirrored
  `bpayStoreEnable` input; its registered default is `0` (`false`).
- VERIFIED: the function is registered in both Game and Glue environments.
- The shared Rust query serves Retail, PTR and Forever. The old guessed `true`
  fallback is not installed on those profiles. It remains unchanged for Mists,
  Era, Anniversary and Wrath, which have no R87 evidence.
- R87 does not establish Forever `shop2Enabled`, update events, argument errors,
  or Lua CVar visibility. This change does not extend R38's claims to those paths.
- The host setter supplies `bpayStoreEnable` without adding Forever event policy.
  Tests cover the default and `false -> true -> false` values in Game and Glue,
  plus the absence of the obsolete bootstrap fallback on evidenced profiles.

Evidence: lt-6cee task description, R87 decompiled Retail 12.1.5 / Forever 1.60.1
findings marked VERIFIED by the coordinator. No decompiled source was read here.
