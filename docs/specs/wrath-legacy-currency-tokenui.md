# Wrath legacy currency and TokenUI

Wrath 12340 legacy globals expose explicitly supplied one-level categories through mutable displayed indices and independent backpack watches. Laptop batch 5 (2026-10-18) supplies the contract; original Blizzard_TokenUI and HybridScrollFrame Lua drive integration tests. Modern C_CurrencyInfo state remains independent.

## What it must do

- [ ] GetCurrencyListSize counts current display rows: each header plus its children only when expanded.
- [ ] GetCurrencyListInfo uses one-based current displayed indices and returns nine positional fields: name, header, expanded, unused, watched, count, extra type, icon, item ID. INFERRED from Mists 5.5.4 (clean room request 104), also for Era and Anniversary: a header returns only the first five, and an index outside the list returns no values.
- [ ] ExpandCurrencyList accepts numeric 0/1 and returns no values; subsequent display indices reflect collapse/expansion immediately.
- [ ] SetCurrencyBackpack accepts numeric 0/1 at the current display index and returns no values. Original UI enforces its three-watch cap.
- [ ] GetBackpackCurrencyInfo returns five positional fields for a watched slot independent of category expansion: name, count, extra type, icon, item ID. An empty slot returns one nil per field. INFERRED: the function has no limit of three slots; the panel has it.
- [ ] Original header clicks and modified watch clicks refresh real widget state. Zero and large counts retain supplied values; original backpack rendering formats them.
- [ ] No Wrath legacy mutation changes modern currency queries/state or other profiles.
- [ ] Era and Anniversary use the same supplied model with the order of their own `Blizzard_TokenUI.lua`: `GetBackpackCurrencyInfo` returns name, count, icon, item ID; `GetCurrencyListInfo` returns 12 fields, without the extra type and with the maximum, has-weekly-maximum, earned-this-week and tradeable values after the icon. The four are 0, false, 0, false: a supplied token has no cap, and the token UI does not use them. `GetNumWatchedTokens` is vendor Lua there. The list is empty by default. INFERRED: Vanilla has no currencies.

## How it works

- [Lua API](../lua-api.md)
- [UI loading](../addon-loading-pipeline.md)

## Implementation inventory

- `crates/sim-base/src/lua_api/globals/real/wrath_currency.rs` — supplied legacy category model and global API.
- `src/lua_api/state.rs` and `crates/sim-base/src/lua_api/state/sim_state.rs` — per-environment state.
- `src/c_api/item_spell/c_currency.rs` — registration boundary, without delegating modern queries to legacy state.

## Tests asserting this spec

- `tests/classic_currency_backpack.rs` — Era and Anniversary token list and backpack frame.
- `tests/wrath_currency_tokenui.rs` — original complete Lua consumers with byte hashes and concrete supplied categories.
- `tests/fixtures/wrath_currency_tokenui.lua` — widget/localization fixture; no currency API replacements. UIErrorsFrame is a MessageFrame; the fourth-watch error assertion follows its next-update insertion boundary, as specified by [Wrath message lifetimes](wrath-widget-labels.md).

## Known gaps (current cycle)

- [ ] SetCurrencyUnused regrouping/order/expansion is unresolved. No XML click handler depending on it is claimed covered.
- [ ] Empty state is intentional: no native Wrath currency catalog is invented. Supplied test item IDs/counts/icons are inputs, not claimed native records.

## Out of scope

Mists equivalence, modern depth-aware list changes, native full-startup compatibility and server currency acquisition.
