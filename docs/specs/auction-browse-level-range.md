# Auction browse level range

VERIFIED: Retail and Forever `Blizzard_AuctionHouseUI/Shared/Blizzard_AuctionHouseSearchBar.lua:143–162` selects the level range. `Blizzard_AuctionHouseFrame.lua:816–823` sends the two bounds to `SendBrowseQuery`. `LevelRangeFrameMixin` in `Blizzard_SharedXML/Shared/InputBox/InputBoxTemplates.lua:374–426` emits zero for an empty edit box.

## Contract

- INFERRED: A nonzero minimum and maximum constrain the catalog's required character level inclusively. A zero or omitted bound imposes no condition on that side.
- INFERRED: A constrained query excludes rows whose required level cannot be resolved. Removing the level filter restores the original catalog, subject to the other active selection criteria.

## Evidence

`tests/auction_chat_consumer_regressions.rs::original_level_filter_applies_both_bounds` operates the original search controls and reads the visible results and API results.

UNKNOWN: Native treatment of commodity required levels, absent catalog entries and expansion normalization.
