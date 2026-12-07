# Auction browse sort

VERIFIED: Retail and Forever `AuctionHouseEnumsDocumentation.lua:122–135` define Price, Name and Level as 0, 1 and 2. `AuctionHouseDocumentation.lua:1005` (Retail) and `:1021` (Forever) declare `SendBrowseQuery`. The selected shared `Blizzard_AuctionHouseFrame.lua:701–730,794–823` sends the requested sorts when the original header is clicked.

## What it must do

- [ ] INFERRED: A browse query on Retail or Forever projects the catalog in the requested sort order and direction without changing the catalog. Price, Name and Level are supported; equal keys retain input order.

## Tests asserting this spec

- `tests/auction_chat_consumer_regressions.rs`: `original_price_header_sorts_both_directions` uses the original Price header with two price arrangements.

## Out of scope

- UNKNOWN: Native tie-break rules and item-detail, bid and owned-auction sort behavior.
