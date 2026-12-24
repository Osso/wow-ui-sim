# Classic item tooltips

The `GameTooltip` setters of merchant and loot rows on Mists, Era, Anniversary and Wrath. These clients have no `TooltipDataHandler` accessors on `GameTooltip`. Source: `src/lua_api/frame/methods/widgets/tooltip/merchant_loot.rs`.

## What it must do

### Merchant and loot

| Method | Row | Stock caller (Mists; Era and Anniversary where the path differs) |
|---|---|---|
| `SetMerchantItem(index)` | merchant offer | `TBC/MerchantFrame.lua:631`; `Vanilla/MerchantFrame.lua:620` |
| `SetBuybackItem(index)` | buyback entry | `TBC/MerchantFrame.lua:635`; `Vanilla/MerchantFrame.lua:624` |
| `SetMerchantCostItem(index, ordinal)` | part of an extended cost | `Blizzard_MoneyFrame/Classic/MoneyFrame.xml:331` |
| `SetLootItem(slot)` | item loot slot | `Classic/LootFrame.lua:356` |
| `SetLootCurrency(slot)` | currency loot slot | `Classic/LootFrame.lua:361` |
| `SetLootRollItem(rollID)` | group loot roll | `Classic/LootFrame.xml:516` |

Wrath has all of them except `SetLootCurrency`: the 3.3.5a UI does not call it.

- [ ] An item row shows the lines of `SetItemByID` for its item, and `OnTooltipSetItem` runs after the lines.
- [ ] A currency loot slot, and a currency part of a cost, show the lines of `C_TooltipInfo.GetCurrencyByID` of the client. No `OnTooltipSet*` script runs.
- [ ] The cost ordinal is the ordinal of `GetMerchantItemCostItem`: items first, then currencies.
- [ ] An empty or unknown row adds no lines and raises no error. EMULATED.

## Tests asserting this spec

- `tests/classic_item_tooltips.rs` (Mists, Era, Anniversary)
- `tests/classic_merchant.rs` (Mists, Era, Anniversary)
- `tests/wrath_world_trade/merchant.rs` (Wrath)

## Known gaps (current cycle)

- [ ] UNVERIFIED (native): line order, extra lines and colors of each setter. Native merchant, buyback, loot and roll tooltips can show the stack or instance data of the row; the simulator shows the item data only.
- [ ] `GetLootSlotInfo` has no currency projection: the loot button of a currency slot shows "Unknown Item".
