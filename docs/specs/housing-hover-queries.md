# Housing hovered decor queries

Evidence: clean-room 2026-12-20 item 15, Retail 70688 and Forever 70707. Both pinned profiles declare `GetHoveredDecorInfo` on `C_HousingDecor`, `C_HousingBasicMode`, `C_HousingExpertMode`, `C_HousingCustomizeMode` and `C_HousingCleanupMode`.

## What it must do

- [ ] All five API entries read the same hovered placed-decor instance. The namespace does not select or filter the instance.
- [ ] A missing instance returns nil. Native handling uses a common mode and handle gate. The exact mode predicate is UNKNOWN and this change does not invent it.

## Tests

`tests/housing_hover_queries.rs::housing_hover_queries_share_the_observed_instance` supplies two valid placed decor records, switches the hover observation, and checks every entry before clearing the handle.
