# Auction House commodity quotes

`C_AuctionHouse` serves supplied commodity listings to the original Auction House buy panel and confirmation dialog. The preview and the quote are separate (R88h142; `Blizzard_AuctionHouseFrame.lua:683–690`, `Blizzard_AuctionHouseCommoditiesBuyFrame.lua:64–81,103–126`, and `Blizzard_AuctionHouseBuyDialog.lua:139–163`).

## What it must do

- [ ] Publish commodity results so the original buy panel can compute a preview. The initial selection writes the browse minimum to both price fields. Quantity changes add prices from the result rows in order, excluding the player's units. INFERRED: Deliver supplied lots least expensive first and reply to the list's refresh request at the next timer boundary, after the original panel registers its listeners.
- [ ] Publish `COMMODITY_PRICE_UPDATED(updatedUnitPrice, updatedTotalPrice)` or `COMMODITY_PRICE_UNAVAILABLE()`; do not send an item ID as a price. Retail `AuctionHouseDocumentation.lua:1340–1356`, PTR and Forever `:1356–1372`, and Mists `:1301–1317` declare this payload.
- [ ] INFERRED (R88h142): The quoted unit price is a rounded-up weighted average in copper, and the quoted total is the exact cost of all requested units. The existing simulator quote window expires on the simulation clock.
- [ ] A matching, unexpired quote can complete only if the requested units and price are still available and the buyer can pay. Remove those units, debit the quoted total and store the units ([placement](bag-placement.md)). VERIFIED on Retail (clean room answer 287), INFERRED elsewhere: the request sends `AUCTION_HOUSE_THROTTLED_MESSAGE_SENT`, and the reply starts with `AUCTION_HOUSE_THROTTLED_MESSAGE_RESPONSE_RECEIVED`.
- [ ] Success: `COMMODITY_PURCHASE_SUCCEEDED` without a payload, then `AUCTION_HOUSE_SHOW_COMMODITY_WON_NOTIFICATION(name, quantity)`; natively the notification can also come first. No client sends the declared `COMMODITY_PURCHASED` (INFERRED: no sender found), and no stock Lua file listens to it.
- [ ] Failure: `COMMODITY_PURCHASE_FAILED` without a payload, and the quote ends. Bags without room: only the inventory error, and the quote stays. The stock dialog then stays in its purchase state.
- [ ] VERIFIED on Retail: a confirmation without a matching, unexpired quote sends no event.

## Tests asserting this spec

- `tests/visible_ui_defects.rs`: `retail_commodity_dialog_confirms_two_quantities`.
- `tests/c_auction_house_bid_purchase.rs`: the events of the reply.
- `tests/bag_placement.rs`: `a_commodity_purchase_without_room_costs_nothing`.

## Out of scope

- UNKNOWN: exact quote unit-price rounding and server lock policy. No server access or live purchase is involved.
