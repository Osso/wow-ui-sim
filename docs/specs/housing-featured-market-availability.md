# Housing featured-market availability

`C_HousingCatalog.HasFeaturedEntries` reads the current host's featured-market availability observation. VERIFIED: Retail and Forever `HousingCatalogUIDocumentation.lua:287` declare the Boolean query. Retail `Blizzard_HousingEventHandler.toc:3–5` selects `Blizzard_HousingEventHandler.lua:10–12`; its original `HousingFramesUtil.IsHousingMarketShopAvailable` combines the feature, public-store and featured-entry gates. `Blizzard_HouseEditorStorageFrame.lua:215–223` uses that helper for cart visibility.

## What it must do

- [ ] INFERRED: return the supplied Boolean observation, with false before supply.
- [ ] INFERRED: allow the host to replace the observation using `A_Admin.SetHousingFeaturedEntriesAvailable`; keep the separate market-shop policy independent.
- [ ] The original market-shop gate distinguishes available from unavailable featured entries when the other policies permit the shop.

## How it works

- [UI consumer-selection evidence](../wiki/investigations/consumer-selection-and-red-proof.md)

## Implementation inventory

- `src/c_api/c_housing/presentation.rs` — query and host observation setters.
- `src/lua_api/state/support_types.rs` — the observation and independent shop policy.

## Tests asserting this spec

- `tests/visible_ui_defects.rs::housing_market_shop_tracks_supplied_featured_availability`

## Known gaps (current cycle)

- [ ] UNKNOWN: native featured-entry eligibility and catalog-fetch lifecycle. The supplied observation does not synthesize a list of products or bundles.

## Out of scope

Market transactions, bundle contents, and native server synchronization.
