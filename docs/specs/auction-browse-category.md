# Auction House browse category selection

Retail and Forever forward category filters through the original Shared Auction House search. The supplied market catalog remains intact.

## What it must do

- [ ] INFERRED (R88h194): An empty filter array imposes no class restriction. Otherwise keep a catalog item if any record matches its class and every supplied subclass and inventory type. An omitted optional field imposes no restriction; explicit zero is a value.
- [ ] Clearing the original category restores all rows permitted by other active filters.

VERIFIED (selected consumer and declarations): Retail `Blizzard_AuctionHouseUI/Shared/Blizzard_AuctionHouseCategoriesList.lua:106–132,176–182`, `Blizzard_AuctionHouseFrame.lua:794–825`, `AuctionHouseDocumentation.lua:1005,1545`; Forever selects the equivalent Shared category list and frame, with declarations `:1021,1561`. Native parser reads optional fields separately; OR/AND matching is inferred from the category construction, not verified server behavior.

## Implementation inventory

- `src/lua_api/globals/missing_surface/auction_house/registry_and_rows.rs`: applies query selection to the existing browse projection using the item catalog.

## Tests asserting this spec

- `tests/auction_chat_consumer_regressions.rs`: Weapons and Armor category buttons, exact API and displayed result IDs, and restored browse results when cleared.

## Out of scope

UNKNOWN: native server aliases and malformed-filter policy. Do not invent slot equivalences absent from the query.
