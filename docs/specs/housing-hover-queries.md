# Housing hovered decor queries

Evidence: clean-room 2026-12-20 item 15, Retail 70688 and Forever 70707. Both pinned profiles declare `GetHoveredDecorInfo` on `C_HousingDecor`, `C_HousingBasicMode`, `C_HousingExpertMode`, `C_HousingCustomizeMode` and `C_HousingCleanupMode`.

## What it must do

- [ ] All five API entries read the same hovered placed-decor instance. The namespace does not select or filter the instance.
- [ ] A missing instance returns nil. Native handling uses a common mode and handle gate. The exact mode predicate is UNKNOWN and this change does not invent it.
- [ ] The placed-decor list's hover input updates that same observation. See pinned `Blizzard_HouseEditorPlacedDecorList.lua:140,257,269`.
- [ ] VERIFIED (clean-room answer 575): `C_HousingDecor.GetHoveredDecorDebugInfo` and the `C_HouseExterior` functions `GetHoveredFixtureDebugInfo`, `GetSelectedFixtureDebugInfo` and `GetFixtureDebugInfoForGUID` give one nil, also with a target. The last one needs its GUID argument. INFERRED: `C_HousingDecor.GetSelectedDecorDebugInfo` and `C_HousingDecor.GetDecorDebugInfoForGUID` do the same. VERIFIED (answer 651l): `C_HousingCatalog.GetCatalogEntryDebugInfoForID` gives nil after a check of the two fields of its argument.

## Forever model

Forever's placed-decor list, instance, selection, and hover queries read the same placed-decor records. The temporary Lua placed-decor records remain only for profiles without that model. The default rows are simulator fixtures, not native catalog records.

## Tests

`tests/housing_hover_queries.rs` switches between two supplied placed decor records, rejects a no-op at each entry, and checks that the placed-decor list input and replaced records reach the shared queries.
