# Auction House commodity quotes

`C_AuctionHouse` serves supplied commodity listings to the original Auction House buy panel and confirmation dialog. The preview and the quote are separate (R88h142; `Blizzard_AuctionHouseFrame.lua:683–690`, `Blizzard_AuctionHouseCommoditiesBuyFrame.lua:64–81,103–126`, and `Blizzard_AuctionHouseBuyDialog.lua:139–163`).

## What it must do

- [ ] Publish commodity results so the original buy panel can compute a preview. The initial selection writes the browse minimum to both price fields. Quantity changes add prices from the result rows in order, excluding the player's units. INFERRED: Deliver supplied lots least expensive first and reply to the list's refresh request at the next timer boundary, after the original panel registers its listeners.
- [ ] Publish `COMMODITY_PRICE_UPDATED(updatedUnitPrice, updatedTotalPrice)` or `COMMODITY_PRICE_UNAVAILABLE()`; do not send an item ID as a price. Retail `AuctionHouseDocumentation.lua:1340–1356`, PTR and Forever `:1356–1372`, and Mists `:1301–1317` declare this payload.
- [ ] INFERRED (R88h142): The quoted unit price is a rounded-up weighted average in copper, and the quoted total is the exact cost of all requested units. The existing simulator quote window expires on the simulation clock.
- [ ] A matching, unexpired quote can complete only if the requested units and price are still available and the buyer can pay. Remove those units, debit the quoted total and store the units ([placement](bag-placement.md)). Notify success or failure with no arguments; a successful purchase also publishes `COMMODITY_PURCHASED(itemID, quantity)` (Retail `AuctionHouseDocumentation.lua:1358–1378`).

## Tests asserting this spec

- `tests/visible_ui_defects.rs`: `retail_commodity_dialog_confirms_two_quantities`.

## Out of scope

- UNKNOWN: Native order of reply events, exact quote unit-price rounding and server lock policy. No server access or live purchase is involved.
