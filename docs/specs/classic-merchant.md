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
- Repair costs are not modeled.

## Tests

`tests/classic_merchant.rs`, `tests/keep_models_88.rs`.
