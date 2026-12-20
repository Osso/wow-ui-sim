# Housing hovered decor queries

Evidence: clean-room 2026-12-20 item 15, Retail 70688 and Forever 70707. Both pinned profiles declare `GetHoveredDecorInfo` on `C_HousingDecor`, `C_HousingBasicMode`, `C_HousingExpertMode`, `C_HousingCustomizeMode` and `C_HousingCleanupMode`.

## What it must do

- [ ] All five API entries read the same hovered placed-decor instance. The namespace does not select or filter the instance.
- [ ] A missing instance returns nil. Native handling uses a common mode and handle gate. The exact mode predicate is UNKNOWN and this change does not invent it.
- [ ] The placed-decor list's hover input updates that same observation. See pinned `Blizzard_HouseEditorPlacedDecorList.lua:140,257,269`.

## Tests

`tests/housing_hover_queries.rs` switches between two supplied placed decor records, rejects a no-op at each entry, and checks that the placed-decor list input reaches the shared queries.
