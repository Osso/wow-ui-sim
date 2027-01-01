# Retail auction item search presentation

`C_AuctionHouse` result rows must retain supplied market identity and optional values through the original Auction House buy and sell views. R88h263 verifies the Retail 12.1.5.70783 declarations in `AuctionHouseDocumentation.lua:1632–1672` and the original consumers; native service query and link behavior remain unknown.

## What it must do

- [ ] An ordinary specific result has the actual item key and an optional exact listing link. INFERRED: if no link is supplied, use the row key for tooltip identity and represented item level; do not synthesize a template link. Preserve seller and time-left presentation.
- [ ] INFERRED: ordinary equipment search with a cleared level and suffix exposes supplied matching equipment listings with their actual keys. Exact nonzero-level requests remain exact. The original sell comparison can select the cheaper listing at the carried item's level, not the cheapest different-level listing.
- [ ] INFERRED: ordinary catalog weapon and armor keys report equipment true, ordinary non-equipment false. The original browse cells display the represented level only when the level is not hidden.
- [ ] `RequestMoreItemSearchResults` and `RequestMoreCommoditySearchResults` return `hasFullResults`: true for complete results. VERIFIED declarations in each `AuctionHouseDocumentation.lua`: Retail 939–965, PTR and Forever 955–981, Mists, Era and Anniversary 892–916. The original buy and sell views then stop asking, and a hovered row keeps its tooltip. INFERRED: a commodity or item search with no results held counts as complete, as `HasFull*SearchResults` does. Wrath ships no declaration and no consumer; it gives the same value.
- [ ] All three nullable prices preserve independent presence. INFERRED: the admin's Retail bid-only zero buyout sentinel represents no buyout. A supplied positive buyout appears in the Buyout Price cell, and other numeric zeros retain their presence. The purchase logic retains its existing numeric boundary behavior.

## How it works

See [auction item buyout](auction-item-buyout.md), [auction buyout sorting](auction-item-buyout-sort.md), and [auction item-key sample links](auction-item-key-sample-link.md).

## Implementation inventory

- `crates/sim-housing/src/lua_api/globals/admin_auction_house.rs`: supplied search result boundary.
- `crates/sim-base/src/lua_api/state_types/auction_house.rs`: optional result fields.
- `src/lua_api/globals/missing_surface/auction_house/`: item-key info, query result projection and purchase boundary.

## Tests asserting this spec

- `tests/retail_ui_fix58.rs`: original hover, sell comparison, browse name and bid-only buyout consumers; fixtures in `tests/fixtures/ui_fix_78/`.
- `tests/c_auction_house_item_search.rs`: exact seeded fields, full-key separation and the item `hasFullResults`.
- `tests/c_auction_house_commodity_search.rs`: the commodity `hasFullResults`.
- `tests/c_auction_house_bid_purchase.rs`: existing settlement behavior.

## Known gaps (current cycle)

- [ ] UNKNOWN (R88h263): native 70783 listing link bytes/absence policy, exact result matching/grouping, sort and pagination, special equipment classification, and price triplets for bid-only/buyout-only/no current bid. The supplied fixtures are not captured native listings.

- [ ] `RequestMoreCommoditySearchResults` has the same declaration and still returns the inverse; its one consumer ignores the value. Forever, Mists, Era and Anniversary also keep the inverse for items.

## Out of scope

Other Auction House fields, pet and special equipment policies, unrelated settlement behavior, and other profiles' presentation.
