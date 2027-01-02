# Housing catalog market and filter inputs

INFERRED: Retail, PTR and Forever expose three independent host-supplied catalog inputs. The pinned declarations define their result shapes, but do not establish live service data. See [housing catalog category snapshots](housing-catalog-categories.md).

## What it must do

- [ ] `C_HousingCatalog.GetCartSizeLimit()` returns the supplied integer capacity. `A_Admin.SetHousingCartSizeLimit(limit)` replaces it. The existing offline capacity of 20 is preserved before supply; UNKNOWN native default.
- [x] VERIFIED in the original market-cart consumer: with one existing item, capacity 1 rejects another item and capacity 2 accepts it.
- [ ] `C_HousingCatalog.GetCatalogEntryRefundTimeStampByRecordID(entryType, recordID)` returns the exact supplied timestamp or nil. `A_Admin.SetHousingCatalogRefundTime(entryType, recordID, timestamp)` sets or clears that key.
- [x] VERIFIED in the original decor tooltip: instructions appear when a timestamp is supplied and disappear after clearing it.
- [ ] `GetFeaturedSmallProducts` and `GetMarketInfoForDecor` answer from the products of `A_Admin.SetHousingMarketProducts(json)`; the market starts empty. `bundleIDs` lists the supplied bundles that contain the decor. INFERRED: the first supplied product answers for a decor with several variants.
- [ ] VERIFIED (clean-room answer 570): `HousingMarketActionAddToCart`, `ClearCart`, `RemoveFromCart` and `ViewInStore` only report to the telemetry of the client and return nothing. `withPreview` takes each value but nil. A tainted caller gets `ADDON_ACTION_FORBIDDEN` before the arguments are read. The cart is Lua state of `Blizzard_HousingMarketCart`.
- [ ] `RequestHousingMarketInfoRefresh` and `RequestHousingMarketRefundInfo` take and return nothing; the products of the host are always current.
- [ ] `C_HousingCatalog.GetAllFilterTagGroups()` returns a fresh sequence of `groupID`, `groupName`, and nested `tags` records (`tagID`, `tagName`, `orderIndex`, `anyAssociatedEntries`). `A_Admin.SetHousingCatalogFilterGroups(json)` replaces the sequence. Unsupplied groups are empty. Tag matching and native ordering are UNKNOWN.
- [x] VERIFIED in the original filter menu: supplied groups 31 and 47 appear with their tag checkbox, which reflects selected/unselected searcher state.

VERIFIED: Retail `HousingCatalogUIDocumentation.lua:43–49,83–90,171–184` declares the queries; `HousingCatalogConstantsDocumentation.lua:98–116` declares the tag structures. `Blizzard_HousingTemplates.toc:3–5,9–10,15–16` selects the original catalog entry and filter Lua/XML; `Blizzard_HousingCatalogEntry.lua:520–589` uses the timestamp; `Blizzard_HousingCatalogFilters.lua:3–14,163–176` uses filter groups. `Blizzard_HousingMarketCart.toc:4–7,9–10` selects the Game-only cart; `Blizzard_HousingMarketCartTemplates.lua:434–443,525–548` enforces the supplied capacity.

## How it works

- [C API architecture](../wiki/systems/lua-api.md)
- [Consumer selection and RED proof](../wiki/investigations/consumer-selection-and-red-proof.md)

## Implementation inventory

- `src/c_api/c_housing/catalog/market_inputs.rs` — supplied state, admin writers, and queries.
- `crates/sim-housing/src/c_api/c_housing/catalog/products.rs`, `crates/sim-housing-state/src/market.rs` — products.
- `crates/sim-housing/src/c_api/c_housing/catalog/snapshot.rs` — fresh filter-group snapshots.

## Tests asserting this spec

- `tests/housing_catalog.rs::the_market_answers_the_supplied_products`, `::the_market_starts_without_products`
- `tests/blizzard_housing_templates_loads.rs::original_catalog_cart_respects_supplied_limit`
- `tests/blizzard_housing_templates_loads.rs::original_catalog_filters_apply_supplied_group_ids`
- `tests/housing_catalog.rs::original_filter_menu_toggles_the_searcher` (Retail and PTR); the searcher rules are in [catalog variants](housing-catalog-variants.md)
- `tests/blizzard_housing_templates_loads.rs::original_catalog_tooltip_tracks_refund_timestamp`

## Known gaps (current cycle)

- [ ] UNKNOWN: native policy, service acquisition, timestamp expiration, and tag ordering/matching. No automatic service events are modeled.

## Out of scope

Purchases, refunds, remote synchronization, filter matching, and non-Retail behavior.
