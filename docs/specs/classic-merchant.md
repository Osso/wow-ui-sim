# Merchant offers on Mists, Era and Anniversary

The original `MerchantFrame` (`Blizzard_UIPanels_Game_Classic.toc:59-60`: `Vanilla/` for the game type vanilla, `TBC/` for tbc to mists) reads offers, prices and balances. These clients use the same offer, purchase, sale and buyback model as Retail, Forever and Wrath. The host supplies offers with `A_Admin.SetMerchantItems` and `A_Admin.SetMerchantOfferCost`, and opens the merchant with `A_Admin.OpenMerchant`.

## What it must do

- [ ] `GetMerchantItemInfo(index)` returns `name, texture, price, stackCount, numAvailable, isPurchasable, isUsable, extendedCost, currencyID`. The result order is VERIFIED from `MerchantFrame.lua`. INFERRED: the model has one item per purchase, unlimited stock and no currency for sale, thus 1, -1, true, true and nil.
- [ ] `GetMerchantItemID(index)` and `CanMerchantRepair()` read the same offer and merchant.
- [ ] A purchase takes the price from the money, the items and the currencies, and adds the item to the bags. A purchase that the player cannot afford changes nothing.
- [ ] Offer costs and balances are stored amounts. VERIFIED for Mists 5.5.4.70631 (clean room answer 116): `GetMerchantItemCostItem` returns the stored price divided by 100, as an integer, for a currency with the record flag `Currency_100_Scaler`; a stored price of 12,500 shows 125. `CanAffordMerchantItem` compares the stored price with the stored balance.
- [ ] INFERRED: a purchase subtracts the stored price from the stored balance.

## Offers on the cursor

- [ ] A left click puts the offer on the cursor: `GetCursorInfo()` returns `"merchant", index`, the kind that `Classic/ContainerFrame_Shared.lua:1302` and `PaperDollFrame.lua:801` read. The money does not change.
- [ ] A drop on an empty slot of a carried bag buys one item into that slot and clears the cursor. A drop on an occupied slot, a drop without enough money, and a drop after the merchant closed buy nothing and clear the cursor.
- [ ] INFERRED: a drop on an equipment slot, the backpack button or a bag button buys the item into the bags, as a right click does. It does not equip the item.
- [ ] An offer is not an owned item: mail, trade, auction house, guild bank and equipment never take it. This rule applies to all clients.
- [ ] `PickupMerchantItem` sells a held bag item. Index 0 (a drop on the window) and a row without an offer clear a held offer. Wrath uses the same function.
- [ ] INFERRED from Retail: `BuyMerchantItem` releases a held offer, so the confirmation dialog buys one time.

## Repair

The repair buttons of the original `MerchantFrame.xml:217-275` use the repair model of Retail, Forever and Wrath.

- [ ] `GetRepairAllCost()` returns the cost and whether a repair is possible. The cost includes the damaged equipment and the damaged items in the carried bags. Without an open repair merchant it returns 0.
- [ ] `RepairAllItems()` takes that cost and restores the durability. Without enough money it changes nothing.
- [ ] `ShowRepairCursor()` starts the repair mode at a repair merchant. A click on a bag item or an equipped item then repairs only that item, and the mode stays on. `HideRepairCursor()` ends the mode. INFERRED: `CloseMerchant()` ends it too, on all clients.
- [ ] `SetBagItem` returns `hasCooldown, repairCost`, and `SetInventoryItem` returns `hasItem, hasCooldown, repairCost`. The result order is VERIFIED from `ContainerFrame_Shared.lua:1430` and `PaperDollFrame.lua:871`. The cost is nil without an open repair merchant. Wrath uses the same results.
- [ ] INFERRED: a click on an equipped item without enough money sends `UI_ERROR_MESSAGE` with `ERR_NOT_ENOUGH_MONEY`.
- [ ] `ShowBuybackSellCursor(index)` shows the buy cursor for a buyback item.

INFERRED: the cost is the sell price multiplied by the lost part of the durability. The project has no export of the client's durability cost tables.

## Cursors

`docs/specs/merchant-cursor-presentation.md` gives the selectors.

- [ ] A bag item with a sell price shows the buy cursor at a merchant: `ContainerFrame_Shared.lua:1458` calls `C_Container.ShowContainerSellCursor`. INFERRED: the Retail function applies here.
- [ ] An offer under the pointer shows the buy cursor, or the unable-to-buy cursor without enough money.
- [ ] The dress-up key shows the inspect cursor. The repair cursor returns after it.

## Record flags

VERIFIED from `data/db2/mists-5.5.4.70268/CurrencyTypes.csv`, column `Flags_0`. `Currency_100_Scaler` is bit 8 (`CurrencyConstantsDocumentation.lua:50`).

| ID | Currency | `Flags_0` | Bit 8 |
|---|---|---|---|
| 390 | Conquest | 392 | set |
| 395 | Justice Points | 88 | set |
| 396 | Valor Points | 456 | set |
| 515 | Darkmoon Prize Ticket | 2 | not set |
| 697 | Elder Charm of Good Fortune | 2242 | not set |
| 738 | Lesser Charm of Good Fortune | 64 | not set |
| 777 | Timeless Coin | 16450 | not set |

## Limits

- UNKNOWN: the amount in the currency link of `GetMerchantItemCostItem`; the simulator writes the stored amount. UNKNOWN: a scaled price on Era and Anniversary; the simulator returns the stored price.
- The client's `GetMerchantItemInfo` also checks currency eligibility (VERIFIED, answer 116). The offer model has no such requirement.
- Retail and Forever `PickupMerchantItem` still puts an invented item ID on the cursor. The native result is UNKNOWN.
- A repair with guild bank money is not modeled.
- The item table holds only a few original items. An item without a row has no sell price: it cannot be sold, and its repair cost is 0.
- `hasCooldown` is always false.

## Tests

`tests/classic_merchant.rs`, `tests/keep_models_88.rs`.
