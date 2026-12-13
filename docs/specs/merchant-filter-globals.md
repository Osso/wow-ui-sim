# Merchant filter globals

Status: implemented simulator model; Rust filter on Retail and
Forever only (base gate). Every other profile keeps base
publication and behavior.

Authority: runtime-selected `MerchantFrame` consumers in the
Retail and Forever Blizzard UI caches (see Consumer evidence).
No decomp answer covers the native initial value.

## What it must do

- [x] `GetMerchantFilter()` returns the selected filter as a number;
      the initial value is 0 (all items).
- [x] `SetMerchantFilter(filter)` stores the filter; `nil` stores 0.
- [x] `ResetSetMerchantFilter()` restores the class filter (2) and
      returns no values.
- [x] `GetMerchantItemID(index)` returns the item ID visible at a
      1-based filtered index, or no values when out of range.
- [x] The trio registers from
      `src/lua_api/globals/real/merchant_filter.rs` only on Retail
      and Forever (base gate). The Rust trio and `GetMerchantItemID`
      are never published elsewhere; Ptr additionally publishes the
      Lua reset from `merchant_filter_state.rs` (below).
- [x] Ptr keeps base behavior: the Lua-local `Get`/`Set` pair plus
      the inferred `ResetSetMerchantFilter` (`SetMerchantFilter(2)`)
      from `merchant_filter_state.rs`; no Rust trio and no
      `GetMerchantItemID` there. Filtering there must not
      change `GetMerchantNumItems()` identity semantics beyond base.
- [x] Mists, Wrath, Era and Anniversary keep the Lua-local
      `Get`/`Set` pair only (`merchant_filter_state.rs`); no reset
      global and no `GetMerchantItemID`.
- [x] On Retail and Forever, `GetMerchantNumItems()`, the merchant
      item ID, affordability (`CanAffordMerchantItem`), the merchant
      cost tooltip (`C_TooltipInfo.GetMerchantCostItem`), and the
      merchant-item tooltip (`C_TooltipInfo.GetMerchantItem`) all
      read the same filtered visible row: the item at a filtered
      index is the same in list, item ID, affordability, and tooltip,
      including for offers with an extended cost.

## Consumer evidence

- VERIFIED (Retail/Forever caches): `Mainline/MerchantFrame.lua`
  calls `ResetSetMerchantFilter()` in `MerchantFrame_OnShow`,
  `SetMerchantFilter(filter)`, `GetMerchantFilter()`, and
  `GetMerchantItemID(index)`; `GameTooltip:SetMerchantItem` hovers
  the same index.
- VERIFIED (Ptr base): the Lua-local pair and inferred reset are the
  base `merchant_filter_state.rs` behavior; widening Ptr to the Rust
  trio changed the visible-row identity (cost-identity regression),
  so base is restored.
- VERIFIED (Mists/Wrath/Era/Anniversary): no Rust trio in base; the
  Lua-local pair is the base surface.

## Evidence labels

- Retail/Forever Rust trio: VERIFIED (pre-existing model).
- Ptr Lua-local pair + inferred reset: VERIFIED base behavior;
  native Ptr applicability of the reset is INFERRED from the shared
  path (base comment).
- Native initial value off Retail/Forever: UNKNOWN; 0 matches the
  base Lua fallback and the Rust default.
- Retail/Forever visible-row mapping for affordability, cost
  tooltip, and merchant-item tooltip: INFERRED from the
  list/item-ID/tooltip identity contract; locked by the
  extended-cost regression test.

## Tests asserting this spec

`tests/keep_models_88.rs`:
`merchant_filter_round_trips_distinct_values_and_reset_restores_class`
(Retail/Forever),
`merchant_filter_ptr_keeps_base_lua_local_pair_and_reset` (Ptr),
`merchant_filter_lua_local_pair_on_classic_profiles`
(Mists/Wrath/Era/Anniversary),
`merchant_filter_getter_is_rust_producer` (Retail/Forever),
`merchant_filtered_index_agrees_for_extended_cost` (Retail/Forever).
`tests/merchant_filter.rs` and `tests/merchant_purchases.rs`
(`merchant_filtered_extended_cost_follows_visible_row`) exercise the
original `MerchantFrame` open/filter route on Retail/Forever, and
`merchant_filter.rs::retail_filtered_hover_agrees_with_cost`
(Retail) hovers the rendered item and cost buttons through the real
dropdown before comparing them; `tests/forever_visible_ui_42.rs`
exercises the same hover route on Forever.
