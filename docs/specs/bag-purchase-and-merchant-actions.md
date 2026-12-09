# Bag purchase costs and merchant actions

VERIFIED: Forever 1.60.1.70707 and pinned Retail both declare `GetContainerItemPurchaseCurrency`, `GetContainerItemPurchaseInfo`, `GetContainerItemPurchaseItem`, and `UseHearthstone` in `ContainerDocumentation.lua:225,244,262,598`. Both declare `C_MerchantFrame.SellAllJunkItems` in `MerchantFrameDocumentation.lua:86`.

## What it must do

- [x] INFERRED: Return the supplied, live purchase summary and its item/currency display rows for the same owned identity. Index each row type by its separate one-based positive-cost ordinal. Return no values for an absent, expired or excluded record or a missing detail at that ordinal.
- [x] VERIFIED (selected consumer): The original container refund popup reads the summary and displays the item and currency costs. It does not complete a refund on display.
- [x] INFERRED: Bulk sale requires an open merchant and enabled junk-sale capability. Use the same known, positively priced poor-quality stack test as the count, including Forever's bag exclusion flag. Settle sales through the existing money and buyback path; notify changed bags. Native acceptance and event ordering are UNKNOWN (R88h168).
- [x] INFERRED: If the carried general bags have no empty slots, an affordable purchase on Retail or Forever can fit into a single compatible stack without exceeding the catalog stack limit. The wallet and stack change only after the model finds room for the purchase.
- [x] VERIFIED (Retail R88h234): A cheap refundable merchant-cursor checkout through `C_Container.PickupContainerItem` requests the clicked bag and slot before clearing the cursor. A cheap nonrefundable cursor checkout and ordinary right-click use `BuyMerchantItem` without a destination and clear a held merchant offer before lookup. INFERRED: Settle an affordable targeted purchase in the selected empty carried general slot; untargeted settlement keeps the existing storage policy. A second empty-slot click without a fresh merchant cursor does not buy again. Native placement after settlement is UNKNOWN.
- [x] VERIFIED (R88h235): with an active player, generic `BuyMerchantItem` clears an ordinary owned-item pickup before offer lookup, including a miss. Native pickup leaves the source stack in place; the simulator returns its extracted bag payload to that same slot on checkout.
- [x] INFERRED: `UseHearthstone` returns true only when the carried Hearthstone passes the existing container-use gate and a request is submitted. It must not use bank, empty or invalid slots or claim the player teleported.

## How it works

- [Inventory producer boundaries](../wiki/systems/bank-and-merchant-inventory.md)

## Implementation inventory

- `src/c_api/container_purchase.rs` and `container_purchase/parts.rs`: identity, live cost summary and detail projection.
- `src/c_api/c_merchant_frame/junk.rs`: shared stack selection and bulk sale.
- `src/c_api/container_item_queries.rs`: Hearthstone lookup and accepted use request.
- `src/lua_api/globals/real/merchant_purchases.rs`: purchase placement and payment; shares stack capacity with `src/c_api/container_inventory.rs`.

## Tests asserting this spec

- `tests/container_item_queries.rs`: original price popup, exact detail misses and Hearthstone request acceptance.
- `tests/merchant_junk_count.rs`: original Forever junk confirmation, retained excluded stack, two distinct wallet credits and buyback records.
- `tests/forever_visible_ui_15.rs::original_merchant_buys_into_partial_stack_when_bags_are_full`: original Retail and Forever buy buttons and backpack badges, with two item stacks and exact wallet debits.
- `tests/ui_fix_66.rs`: original refundable and nonrefundable offers with two item/price inputs each, exact wallet debits, cursor consumption and chosen-slot versus untargeted storage.

## Known gaps (current cycle)

- [ ] UNKNOWN: Exact detail misses, native source of cost metadata, native junk exclusions, and native Hearthstone selection priority.

## Out of scope

Refund settlement or cancellation, sale cursor presentation, toy Hearthstones, and teleport/cast completion.
