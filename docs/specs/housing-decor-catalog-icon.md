# Housing decor catalog icon

- [x] INFERRED: `C_HousingDecor.GetDecorIcon(decorID)` reads the icon from the explicitly supplied decor-type base catalog presentation. A missing presentation returns no values, not an invented texture. Non-decor entries with the same identity do not supply an icon.
- [x] VERIFIED: Retail and Forever `HousingDecorUIDocumentation.lua:125–139` declare a file ID return and permit no return. Both `Blizzard_ObjectiveTracker.toc` files select `Blizzard_AdventureObjectiveTracker.lua:236–272`, which forwards the decor icon to the original reward toast (`Blizzard_ObjectiveTrackerShared.lua:225–255`). The original consumer is exercised with two catalog IDs and two icon file IDs.
- [x] INFERRED: Both profiles accept `A_Admin.SetHousingCatalogBaseEntry(json)` to supply the base presentation, including `iconTexture`; legacy profiles retain the previous compatibility provider.
- [ ] UNKNOWN: native icon availability for IDs absent from the catalog or before server acquisition, and native missing-data arity.

## Implementation and tests

- `crates/sim-housing/src/c_api/c_housing/catalog/decor_identity.rs`: query.
- `tests/housing_decor.rs`: `original_collected_decor_toast_tracks_catalog_icon`.
- [Admin catalog input](../admin-api/housing.md).
