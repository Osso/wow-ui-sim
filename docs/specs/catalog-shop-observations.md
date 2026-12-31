# Catalog Shop observations

INFERRED: Retail and Forever Catalog Shop read APIs project a supplied storefront snapshot. `A_Admin.SetCatalogShopObservations(json)` replaces the session's observations; no request goes to a live store.

## What it must do

- [ ] INFERRED: `GetFirstCategoryByProductID` selects the first available category in catalog order containing the product; `GetProductSortOrder` returns its one-based position in the specified section, or nil.
- [ ] INFERRED: `GetProductAvailabilityTimeRemainingSecs` returns the supplied remaining seconds or nil. `IsProductIncludedInAnyBundle` derives membership from the supplied bundle children.
- [ ] INFERRED: `GetVirtualCurrencyBalance` returns the supplied string for the currency code or nil. `FindBestCurrencyProductForNeededAmount` selects the smallest sufficient supplied currency offer of the same code, or nil.
- [ ] INFERRED: `GetFailureInfo` returns the supplied enum and raw result, independently nullable; `ShouldShowHousingWarning` returns the supplied warning flag.
- [ ] INFERRED: `GetSpellVisualInfoForMount` returns the supplied optional `animID` and `spellVisualKitID` fields. `GetRefundableDecors` returns fresh rows for the optional product filter and their minimum remaining seconds (zero for no rows).
- [ ] VERIFIED (clean-room 508-B): `BulkRefundDecors({})` sends `BULK_REFUND_RESULT_RECEIVED(ResultInvalidRequest)` in the call. INFERRED: a list of refundable decors removes their rows and gives `ResultOk` after the call; a list with another decor changes nothing and gives `ResultInvalidRequest`.
- [ ] INFERRED: `RefreshRefundableDecors()` sends `CATALOG_SHOP_REFUNDABLE_DECORS_UPDATED` (VERIFIED: without arguments) after the call.
- [ ] VERIFIED (clean-room answer 568): `OpenCatalogShopInteractionFromHouse()` and `OpenCatalogShopInteractionFromShop()` return a new lowercase identifier (8-4-4-4-12 hexadecimal digits) at each call and send `SHOW_NEW_PRODUCT_NOTIFICATION` before that. They examine neither the shop, the player nor a house. INFERRED: `CATALOG_SHOP_DATA_REFRESH` and `CATALOG_SHOP_FETCH_SUCCESS` with that identifier follow after the call.
- [ ] VERIFIED (508-B): `StartHousingVCPurchaseConfirmation(productID)` records the product for `C_SecureTransfer.GetHousingVCPurchaseProductID()` and sends `SECURE_TRANSFER_HOUSING_CURRENCY_PURCHASE_CONFIRMATION` in the call.

## Signature evidence

VERIFIED: pinned Retail and Forever `Blizzard_APIDocumentationGenerated/CatalogShopDocumentation.lua` declares the ten functions at lines 51, 131, 141, 165, 242, 259, 290, 314, 338 and 451 respectively (in declaration order). The refund structure has `decorGUID`, `timeRemainingSeconds`, `name`, `price`; the mount structure has optional `animID` and `spellVisualKitID`.

VERIFIED: Retail `Blizzard_CatalogShop.toc`, `Blizzard_CatalogShopSharedUtil.toc`, `Blizzard_CatalogShopSharedTemplates.toc` allow both game and glue. `Blizzard_HousingMarketCart.toc` is standard-game, load-on-demand, with dependency `Blizzard_GenericShoppingCart`.

INFERRED: JSON members are `balances` (code to string), `currencyOffers` (rows with `productId`, `currencyCode`, `amount`), `failure` (`errorResultEnum`, `errorResultRaw`), `availabilitySeconds` (product ID to seconds), `spellVisuals` (visual ID to `animId`, `spellVisualKitId`), `refundableDecors` (`productId`, `decorGuid`, `timeRemainingSeconds`, `name`, `price`), and `showHousingWarning`. Absent observations are empty. The shipped empty Hearthsteel balance is migrated from the former temporary scenario (`XVV`, pinned constant, balance `"0"`).

## How it works

- [Catalog Shop product records](catalog-shop-product-structures.md).

## Implementation inventory

- `src/c_api/c_catalog_shop_products/observations.rs`: typed read inputs and projections.
- `src/c_api/c_catalog_shop_products/categories.rs`: category output and shipped navigation defaults.
- `src/c_api/c_catalog_shop_products.rs`: state and publication.

## Tests asserting this spec

- `tests/blizzard_catalog_shop_loads.rs`: original Retail callbacks and provider.
- `tests/api_gaps_32_housing.rs`: shared supplied-state queries.
- `tests/documented_client_functions.rs`: refund and purchase confirmation.

## Known gaps (current cycle)

UNKNOWN: native ordering, pricing/offer selection (including ties and insufficient offers), enum/error policy, clock progression, eligibility, GUID validation, secret argument acceptance, and refund timing source.

## Out of scope

Purchase, refund payment, settlement, session creation and real-world currency transactions; other client profiles.
