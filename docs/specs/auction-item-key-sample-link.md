# Auction item-key sample link

VERIFIED: Forever 70707 `AuctionHouseDocumentation.lua:358–370` declares `GetItemKeySampleLink(itemKey)` as a nullable link for a result without player-applied enchantments, gems, or reforges. `Blizzard_AuctionHouseUI.toc:9,16–19,35–36` selects `Mainline/Blizzard_AuctionHouseSharedTemplates.lua:54`, which reads the link for the original item icon tooltip.

## What it must do

- [ ] **INFERRED:** Resolve the complete supplied item key against its modeled item search bucket, choose its first result, and produce the catalog item display link with supplied variant fields retained and enchant/gem fields cleared. Missing matching results or unknown catalog identity return nil.
- [ ] Two distinct supplied listings must display their respective titles through the original item-buy icon hover.

## Implementation inventory

- `crates/sim-housing/src/lua_api/globals/missing_surface/auction_house/item_search.rs` — sample result projection.

## Tests asserting this spec

- `tests/forever_visible_ui_12.rs` — Teebu's Blazing Longsword and Copper Chain Pants item-buy hover.

## Out of scope

Native sample ordering, unmodeled reforge/socket bonus encoding, and battle pet sample links remain UNKNOWN.
