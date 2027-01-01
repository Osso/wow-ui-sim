# Bag purchase costs and merchant actions

VERIFIED: Forever 1.60.1.70707 and pinned Retail both declare `GetContainerItemPurchaseCurrency`, `GetContainerItemPurchaseInfo`, `GetContainerItemPurchaseItem`, and `UseHearthstone` in `ContainerDocumentation.lua:225,244,262,598`. Both declare `C_MerchantFrame.SellAllJunkItems` in `MerchantFrameDocumentation.lua:86`.

## What it must do

- [x] INFERRED: Return the live purchase summary and the paid items and currencies of the owned item in a bag or an inventory slot. A paid item shows its catalog icon and link, a currency its name. Index each type by its separate one-based ordinal. Return no values for an absent, expired or excluded record or an ordinal without a cost.
- [x] INFERRED (patch notes 3.1): On every client, a bought item that does not stack keeps its price for two hours. Retail, PTR and Forever ask `C_MerchantFrame.IsMerchantItemRefundable`; the other clients need an extended cost.
- [x] VERIFIED (Retail, Mists; clean-room answer 531): `refundSeconds` is the second of the purchase + 7200 - the present second, in whole seconds of the simulator clock. At 0 or less there is no summary.
- [x] VERIFIED (same answer): `ContainerRefundItemPurchase` gives `ERR_INTERNAL_BAG_ERROR` without an item, without a purchase record or without an open merchant. The client checks nothing else.
- [x] INFERRED (the server's part): At an open merchant, `ContainerRefundItemPurchase` takes the item and gives back its money, items and currencies. Without room for the items, with a locked item or after the refund time, nothing changes. An item that the cursor holds is refunded, and the cursor becomes empty.
- [x] Wrath has the globals `GetContainerItemPurchaseInfo`, `GetContainerItemPurchaseItem` and `ContainerRefundItemPurchase`; honor and arena points are the currencies 1901 and 1900. `GetHonorCurrency` and `GetArenaCurrency` give the points and the limit (75,000 and 10,000, INFERRED), because the stock refund dialog compares them. The Wrath currency list and the PvP window show the same amounts, so a purchase lowers them.
- [x] VERIFIED (selected consumer): The original container refund popup reads the summary and displays the item and currency costs. It does not complete a refund on display.
- [x] INFERRED: Bulk sale requires an open merchant and enabled junk-sale capability. Use the same known, positively priced poor-quality stack test as the count, including Forever's bag exclusion flag. Settle sales through the existing money and buyback path; notify changed bags. Native acceptance and event ordering are UNKNOWN (R88h168).
- [x] INFERRED: An affordable purchase goes into the bags as [the placement of a received item](bag-placement.md) says. The wallet and the bags change only after the model finds room for the purchase.
- [x] VERIFIED (Retail R88h234): A cheap refundable merchant-cursor checkout through `C_Container.PickupContainerItem` requests the clicked bag and slot before clearing the cursor. A cheap nonrefundable cursor checkout and ordinary right-click use `BuyMerchantItem` without a destination and clear a held merchant offer before lookup. INFERRED: Settle an affordable targeted purchase in the selected empty carried general slot; untargeted settlement keeps the existing storage policy. A second empty-slot click without a fresh merchant cursor does not buy again. Native placement after settlement is UNKNOWN.
- [x] VERIFIED (R88h235): with an active player, generic `BuyMerchantItem` clears an ordinary owned-item pickup before offer lookup, including a miss. Native pickup leaves the source stack in place; the simulator returns its extracted bag payload to that same slot on checkout.
- [x] INFERRED: `UseHearthstone` returns true only when the carried Hearthstone passes the checks of [item use](item-use.md) and reaches the cast. It must not use bank, empty or invalid slots or claim the player teleported.

## How it works

- [Inventory producer boundaries](../wiki/systems/bank-and-merchant-inventory.md)

## Implementation inventory

- `src/c_api/container_purchase.rs`, `container_purchase/{parts,refund}.rs`: identity, live cost summary, detail projection and refund.
- `crates/sim-items/src/lua_api/globals/real/wrath_globals/world_trade/merchant.rs`: the Wrath globals.
- `crates/sim-items/src/c_api/c_merchant_frame/junk.rs`: shared stack selection and bulk sale.
- `src/c_api/container_item_queries.rs`: Hearthstone lookup and its use ([item use](item-use.md)).
- `src/lua_api/globals/real/merchant_purchases.rs`: purchase and payment.

## Tests asserting this spec

- `tests/container_item_queries.rs`: original price popup, exact detail misses and Hearthstone request acceptance.
- `tests/classic_request_windows.rs` and `tests/wrath_world_trade/merchant.rs`: the stock refund dialog after a right click and after a drop on the merchant window, and a refund without room.
- `tests/merchant_junk_count.rs`: original Forever junk confirmation, retained excluded stack, two distinct wallet credits and buyback records.
- `tests/forever_visible_ui_15.rs::original_merchant_buys_into_partial_stack_when_bags_are_full`: original Retail and Forever buy buttons and backpack badges, with two item stacks and exact wallet debits.
- `tests/ui_fix_66.rs`: original refundable and nonrefundable offers with two item/price inputs each, exact wallet debits, cursor consumption and chosen-slot versus untargeted storage.

## Known gaps (current cycle)

- [ ] UNKNOWN: Exact detail misses, native source of cost metadata, native junk exclusions, and native Hearthstone selection priority.

## Out of scope

Sale cursor presentation, toy Hearthstones, and teleport/cast completion.
