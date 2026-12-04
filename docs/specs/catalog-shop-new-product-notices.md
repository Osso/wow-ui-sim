# Catalog Shop new-product notices

The Store notification flag reads the same supplied catalog IDs as `C_CatalogShop.GetNewProducts`.

## What it must do

- [ ] VERIFIED (R88h161, Forever 70707 and Retail 70688 native): return true precisely when the new-product list is nonempty. INFERRED: the same relationship applies to Retail 70783. Reading either getter does not mutate the supplied list.
- [x] INFERRED: the host replaces the current list using `A_Admin.SetCatalogShopNewProducts`. The Store microbutton reads the new flag on `STORE_STATUS_CHANGED`; a host can deliver that notification separately.

## How it works

- [Catalog shop product model](../../src/c_api/c_catalog_shop_products.rs).

## Implementation inventory

- `src/c_api/c_catalog_shop_products.rs` — uses existing new-product IDs as the single source of truth.
- `src/lua_api/workarounds/temporary/housing_catalog_state.lua` — legacy-only default, not published for Retail or Forever.
- `src/lua_api/globals/admin.rs` — host publication.

## Tests asserting this spec

- `tests/api_gaps_48_consumers.rs::original_store_microbutton_tracks_new_product_notices` — the Retail original event and overlay for two different snapshots.

## Known gaps

- [ ] UNKNOWN: native list update, clear and refresh notifications. Marking a card seen is not a proven list-clear operation.

## Out of scope

- Catalog purchases, entitlement services, and transport.

**VERIFIED (Retail 70783 selection):** `Blizzard_MicroMenu_Mainline.toc:3–10` selects the Mainline Lua/XML; `MainMenuBarMicroButtons.lua:1676–1684,1720–1768` updates the Store button on the event and sets its notification overlay from the getter. `CatalogShopDocumentation.lua:329–335` in both profile caches declares the Boolean.
