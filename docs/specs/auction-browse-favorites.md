# Auction browse favorites

VERIFIED: Retail `AuctionHouseDocumentation.lua:688,778,984,1043` and Forever `:704,794,1000,1059` declare the favorite queries and setter. The selected shared `Blizzard_AuctionHouseSharedTemplates.lua` calls the setter on row click; `Blizzard_AuctionHouseSearchBar.lua:45–69` refreshes the Favorites search button on the favorites event.

## What it must do

- [ ] INFERRED: The full item-key membership changes when the original row button is clicked. A membership change publishes `AUCTION_HOUSE_FAVORITES_UPDATED` so the search button becomes enabled when the set is nonempty and disabled when it is empty.
- [ ] INFERRED: A favorites search selects only matching keys from the market catalog, with the requested sorts. A normal browse query does not retain the favorites-only filter.

## Tests asserting this spec

- `tests/auction_chat_consumer_regressions.rs`: `original_favorite_button_enables_and_filters_search` adds, searches for and removes two distinct items via original controls.

## Out of scope

- UNKNOWN: Native favorite cap, persistence across sessions, and exact event timing.
