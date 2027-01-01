# Housing featured-market availability

`C_HousingCatalog.HasFeaturedEntries` tests the unfiltered featured-bundle collection. VERIFIED (R88h162, Retail 70688 and Forever 70707): the native predicate tests the raw count used by `GetFeaturedBundles`, not the count after filtering rows. INFERRED: the existing Rust featured bundle ID vector represents that collection. VERIFIED: Retail and Forever `HousingCatalogUIDocumentation.lua:287` declare the Boolean query. Retail `Blizzard_HousingEventHandler.toc:3–5` selects `Blizzard_HousingEventHandler.lua:10–12`; its original `HousingFramesUtil.IsHousingMarketShopAvailable` combines the feature, public-store and featured-entry gates. `Blizzard_HouseEditorStorageFrame.lua:215–223` uses that helper for cart visibility.

## What it must do

- [ ] Return false for an empty featured ID vector and true for a nonempty vector, including references that the filtered bundle getter omits.
- [ ] INFERRED: `A_Admin.SetHousingFeaturedBundleIDs` replaces the vector with a supplied JSON array of integer IDs; the separate market-shop policy remains independent.
- [ ] The original market-shop gate distinguishes the raw count from the filtered bundle result when the other policies permit the shop.

## How it works

- [UI consumer-selection evidence](../wiki/investigations/consumer-selection-and-red-proof.md)

## Implementation inventory

- `src/c_api/c_housing_bundles.rs` — shared featured collection, predicate and host replacement.
- `crates/sim-housing/src/c_api/c_housing/presentation.rs` — host policy registration.

## Tests asserting this spec

- `tests/visible_ui_defects.rs::housing_market_shop_tracks_supplied_featured_availability`

## Known gaps (current cycle)

- [ ] UNKNOWN: native collection acquisition, row filter details and update timing relative to catalog-fetch and market refresh events.

## Out of scope

Market transactions, bundle contents, and native server synchronization.
