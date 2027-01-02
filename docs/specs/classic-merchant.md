# Merchant offers on Mists, Era and Anniversary

The original `MerchantFrame` (`Blizzard_UIPanels_Game_Classic.toc:59-60`: `Vanilla/` for the game type vanilla, `TBC/` for tbc to mists) reads offers, prices and balances. These clients use the same offer, purchase, sale and buyback model as Retail, Forever and Wrath. The host supplies offers with `A_Admin.SetMerchantItems` and `A_Admin.SetMerchantOfferCost`, and opens the merchant with `A_Admin.OpenMerchant`.

## What it must do

- [ ] `GetMerchantItemInfo(index)` returns `name, texture, price, stackCount, numAvailable, isPurchasable, isUsable, extendedCost, currencyID`. The result order is VERIFIED from `MerchantFrame.lua`. INFERRED: the model has one item per purchase, unlimited stock and no currency for sale, thus 1, -1, true, true and nil.
- [ ] All clients: the title of the window is the name of the `npc` unit. The host names it with `A_Admin.OpenMerchant(canRepair, name, creatureID)`. Tests: `the_title_is_the_name_of_the_merchant`, `merchant_title_follows_interaction_npc`, `merchant_window_lists_prices_and_buys_on_right_click`.
- [ ] `GetMerchantItemID(index)` and `CanMerchantRepair()` read the same offer and merchant.
- [ ] A purchase takes the price from the money, the items and the currencies, and adds the item to the bags. A purchase that the player cannot afford changes nothing.
- [ ] INFERRED: only carried items pay an item cost: the carried bags and the keyring. An item in a bank bag does not count and is not taken. This rule applies to all clients.
- [ ] A merchant buys an item from a carried bag only. Container 5 is a bank bag on these clients.
- [ ] Offer costs and balances are stored amounts. VERIFIED for Mists 5.5.4.70631 (clean room answer 116): `GetMerchantItemCostItem` returns the stored price divided by 100, as an integer, for a currency with the record flag `Currency_100_Scaler`; a stored price of 12,500 shows 125. `CanAffordMerchantItem` compares the stored price with the stored balance.
- [ ] INFERRED: a purchase subtracts the stored price from the stored balance.

## Offers on the cursor

- [ ] A left click puts the offer on the cursor: `GetCursorInfo()` returns `"merchant", index`, the kind that `Classic/ContainerFrame_Shared.lua:1302` and `PaperDollFrame.lua:801` read. The money does not change.
- [ ] A drop on an empty slot of a carried bag buys one item into that slot and clears the cursor. A drop on an occupied slot, a drop without enough money, and a drop after the merchant closed buy nothing and clear the cursor.
- [ ] The rules below apply to all clients. They are VERIFIED (answer 130) for Retail 70688 and Mists 70631, and INFERRED for the other clients.
- [ ] A drop on the backpack button or on a bag button buys the item into that bag. The client selects the slot.
- [ ] A drop on an equipment slot (`PickupInventoryItem`) buys the item directly into that slot. INFERRED: the slot must be empty and must fit the item; if not, nothing is bought. The answer of the server is UNKNOWN.
- [ ] `EquipCursorItem` and `PlaceAction` buy and assign nothing.
- [ ] A purchase clears the offer. `C_Cursor.GetCursorItem()` returns no values for an offer.
- [ ] An offer is not an owned item: mail, trade, auction house, guild bank and equipment never take it. This rule applies to all clients.
- [ ] `PickupMerchantItem` sells a held own item from a bag or from an equipment slot, before it reads the index. Index 0 is the drop on the window. A part of a split stack is refused and stays on the cursor.
- [ ] The client has no refusal for an item without a sell price: it sends the request and clears the cursor (VERIFIED, answer 260). Simulator policy, the native reply is UNKNOWN: the server refuses that item without an error, so it stays in its slot, unlocked, and the money does not change. The reply comes at once.
- [ ] `PickupMerchantItem` with a held bound item that has trade time left sends `MERCHANT_CONFIRM_TRADE_TIMER_REMOVAL` with the item link. Nothing is sold and the item stays held. `SellCursorItem()`, the answer of the original dialog, sells it without a question. VERIFIED (answer 260) for Retail and Mists. Gap: Retail also compares the item with a player list whose content is UNKNOWN. Wrath has neither the event nor `SellCursorItem` in its interface code.
- [ ] A second pickup of the same item ID, also at another index, clears the offer. Another offer replaces it. An index without an offer clears it.
- [ ] INFERRED from Retail: `BuyMerchantItem` releases a held offer, so the confirmation dialog buys one time.

## Tooltips

`docs/specs/classic-item-tooltips.md` gives the offer, buyback and cost setters of `GameTooltip`.

## Repair

The repair buttons of the original `MerchantFrame.xml:217-275` use the repair model of Retail, Forever and Wrath.

- [ ] `GetRepairAllCost()` returns the cost and whether a repair is possible. The cost includes the damaged equipment and the damaged items in the carried bags (backpack and bags 1–4, not container 5, which is a bank bag). Without an open repair merchant it returns 0.
- [ ] `RepairAllItems()` takes that cost and restores the durability.
- [ ] `ShowRepairCursor()` starts the repair mode at a repair merchant. A click on a bag item or an equipped item then repairs only that item, and the mode stays on. `HideRepairCursor()` ends the mode. `CloseMerchant()` sends `MERCHANT_CLOSED` first and then ends the mode: VERIFIED (answer 130) for Retail and Mists, INFERRED for the other clients.
- [ ] `SetBagItem` returns `hasCooldown, repairCost`, and `SetInventoryItem` returns `hasItem, hasCooldown, repairCost`. The result order is VERIFIED from `ContainerFrame_Shared.lua:1430` and `PaperDollFrame.lua:871`. The cost is nil without an open repair merchant. Wrath uses the same results.
- [ ] `ShowBuybackSellCursor(index)` shows the buy cursor for a buyback item.

- [ ] The cost comes from the client's `DurabilityCosts` and `DurabilityQuality`; see [merchant repair](forever-merchant-repair.md#repair-cost).
- [ ] A repair without enough money changes nothing and sends `UI_ERROR_MESSAGE` with `ERR_NOT_ENOUGH_MONEY`.

## Cursors

`docs/specs/merchant-cursor-presentation.md` gives the selectors.

- [ ] A bag item with a sell price shows the buy cursor at a merchant: `ContainerFrame_Shared.lua:1458` calls `C_Container.ShowContainerSellCursor`. INFERRED: the Retail function applies here.
- [ ] An offer under the pointer shows the buy cursor, or the unable-to-buy cursor without enough money.
- [ ] The dress-up key shows the inspect cursor. The repair cursor returns after it.

## Record flags

VERIFIED from `data/blizzard/db2/mists-5.5.4.70268/CurrencyTypes.csv`, column `Flags_0`. `Currency_100_Scaler` is bit 8 (`CurrencyConstantsDocumentation.lua:50`).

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
- An offer that is dropped on a bag slot through `PickupInventoryItem` buys nothing.
- A repair with guild bank money is not modeled.
- The item table holds only a few original items. An item without a row has no sell price: the server refuses its sale. Its repair cost is 0, because its level, quality and class are not known.
- `hasCooldown` is always false.

## Tests

`tests/classic_merchant.rs`, `tests/merchant_cursor.rs` (all clients), `tests/carried_bag_range.rs` (all clients), `tests/keep_models_88.rs`.
