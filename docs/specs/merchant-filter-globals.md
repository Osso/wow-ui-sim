# Merchant filter globals

Status: implemented simulator model; Rust filter on Retail, Ptr
and Forever only. Other profiles keep base publication.

Authority: runtime-selected `MerchantFrame` consumers in the
Retail, Ptr and Forever Blizzard UI caches (see Consumer
evidence). No decomp answer covers the native initial value.

## What it must do

- [x] `GetMerchantFilter()` returns the selected filter as a number;
      the initial value is 0 (all items).
- [x] `SetMerchantFilter(filter)` stores the filter; `nil` stores 0.
- [x] `ResetSetMerchantFilter()` restores the class filter (2) and
      returns no values.
- [x] `GetMerchantItemID(index)` returns the item ID visible at a
      1-based filtered index, or no values when out of range.
- [x] The trio registers from
      `src/lua_api/globals/real/merchant_filter.rs` only on Retail,
      Ptr and Forever — the profiles whose caches select the
      Mainline `MerchantFrame.lua`. `ResetSetMerchantFilter` is
      never published elsewhere.
- [x] `GetMerchantItemID` also publishes, unfiltered, on Mists,
      Era and Anniversary (their Vanilla/TBC frames call it;
      base published nothing). Wrath publishes nothing.
- [x] Mists, Wrath, Era and Anniversary keep the Lua-local
      `Get`/`Set` pair (`merchant_filter_state.rs`); filtering
      there must not change `GetMerchantNumItems()`.
- [x] Retail, Ptr and Forever filter `GetMerchantNumItems()` and
      the merchant tooltip identity consistently: the item at a
      filtered index is the same in list, item ID, and tooltip.

## Consumer evidence

- VERIFIED (Retail/Ptr/Forever caches): `Mainline/MerchantFrame.lua`
  calls `ResetSetMerchantFilter()` in `MerchantFrame_OnShow`,
  `SetMerchantFilter(filter)`, `GetMerchantFilter()`, and
  `GetMerchantItemID(index)`; `GameTooltip:SetMerchantItem` hovers
  the same index.
- VERIFIED (Mists/Era/Anniversary caches): only Vanilla/TBC
  `MerchantFrame.lua` calls `GetMerchantItemID(index)`; no filter
  trio, no reset.
- VERIFIED (Wrath cache, 0 hits): no merchant filter consumer.

## Evidence labels

- Retail/Forever Rust trio: VERIFIED (pre-existing model).
- Ptr Rust trio: VERIFIED declaration + consumer.
- Mists/Era/Anniversary unfiltered `GetMerchantItemID`: VERIFIED
  call site; unfiltered identity INFERRED (no filter on those
  profiles in base).
- Native initial value off Retail/Forever: UNKNOWN; 0 matches the
  base Lua fallback and the Rust default.

## Tests asserting this spec

`tests/keep_models_88.rs`:
`merchant_filter_round_trips_distinct_values_and_reset_restores_class`,
`merchant_filter_getter_is_rust_producer`,
`merchant_filter_absent_on_mists_wrath_era_anniversary` (publication),
`merchant_item_id_unfiltered_on_mists_era_anniversary`,
`merchant_tooltip_agrees_with_filtered_identity`.
`tests/merchant_filter.rs` exercises the original
`MerchantFrame` dropdown path on Retail/Forever.
