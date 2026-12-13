# Merchant filter globals

Status: implemented simulator model; Rust state on every profile.
Authority: runtime-selected `MerchantFrame` consumers in the
Retail/Forever/Ptr Blizzard UI caches (see Consumer evidence).
No decomp answer covers the native initial value.

## What it must do

- [x] `GetMerchantFilter()` returns the selected filter as a number;
      the initial value is 0 (all items).
- [x] `SetMerchantFilter(filter)` stores the filter; `nil` stores 0.
- [x] `ResetSetMerchantFilter()` restores the class filter (2) and
      returns no values.
- [x] `GetMerchantItemID(index)` returns the item ID visible at a
      1-based filtered index, or no values when out of range.
- [x] All four register from
      `src/lua_api/globals/real/merchant_filter.rs` on every profile
      (Retail, Ptr, Wrath, Mists, Era, Anniversary, WowForever),
      backed by `SimState.merchant_filter`. The temporary Lua state
      (`merchant_filter_state.rs`) is deleted. No profile loses a
      registration it previously had: Retail/Forever already had the
      Rust model; the others had the Lua `Get`/`Set` pair, and
      `ResetSetMerchantFilter` was previously missing entirely on
      Mists/Wrath/Era/Anniversary.

## Consumer evidence

- VERIFIED (Retail): `Blizzard_UIPanels_Game_Mainline.toc:33` selects
  `Mainline/MerchantFrame.lua`; `MerchantFrame_OnShow` (:154) calls
  `ResetSetMerchantFilter()`, `:33` calls `SetMerchantFilter(filter)`,
  `:40` reads `GetMerchantFilter()`.
- VERIFIED (Forever/Ptr caches): `[Family]\MerchantFrame.lua` with
  `[AllowLoadGameType mainline]` selects the same call sites.
- INFERRED: the same Rust state shape on Ptr/Mists/Wrath/Era/
  Anniversary. Native initial value on those profiles is UNKNOWN;
  0 matches the deleted Lua fallback and the Retail model default.

## Evidence labels

- Retail/Forever Rust registration: VERIFIED (pre-existing model).
- Reset value 2 on Retail: VERIFIED (consumer + pre-existing model).
- Widening to Ptr/Mists/Wrath/Era/Anniversary: INFERRED.
- Native initial value off Retail/Forever: UNKNOWN.

## Tests asserting this spec

`tests/keep_models_88.rs`:
`merchant_filter_round_trips_distinct_values_and_reset_restores_class`,
`merchant_filter_getter_is_rust_producer`. RED at base
`bc52de85c7` (commit `b603095019`): `ResetSetMerchantFilter` nil on
Mists/Wrath/Era/Anniversary; Lua producer off Retail/Forever.
