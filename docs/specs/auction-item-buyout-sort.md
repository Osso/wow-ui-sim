# Individual auction buyout sorting

VERIFIED: Retail and Forever `AuctionHouseEnumsDocumentation.lua:133` define `AuctionHouseSortOrder.Buyout = 4`. The selected Shared `Blizzard_AuctionHouseTableBuilder.lua:1094–1106` and `Blizzard_AuctionHouseFrame.lua:701–758` send the requested sort to `SendSearchQuery`. The original `Blizzard_AuctionHouseItemBuyFrame.lua:65–112` reads the corresponding item-search bucket.

## Contract

- INFERRED: A buyer query with Buyout sort orders the matching item-key bucket by the supplied buyout amounts, in the requested direction. Equal keys retain the prior order. Auction ID and all listing fields remain attached to the listing.
- Other item keys, selling and commodity searches are unaffected.

## Evidence

`tests/auction_chat_consumer_regressions.rs::original_buyout_header_sorts_individual_listings` uses the original Buyout header for two input arrangements and both directions.

UNKNOWN: Native tie-break, zero-buyout and other item-sort behavior.
