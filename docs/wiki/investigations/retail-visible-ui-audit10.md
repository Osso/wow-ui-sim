# Retail visible UI audit 10

Eight producer defects and one incorrectly identified currency row in the selected Retail 12.1.5.70783 panels.

## Observed causes and producer boundaries

| Route | Evidence and implementation |
| --- | --- |
| Hunter Stable | **VERIFIED:** `Blizzard_StableUI.lua:278–292` sends both slot IDs to a missing API and records the selected destination after the API returns. The Rust transfer exchanges the observed records and active membership. **INFERRED:** the next timer boundary acknowledges with `PET_STABLE_UPDATE`. |
| Professions Create | **VERIFIED:** `Blizzard_ProfessionsTransaction.lua:303–309,352–355,816–858` omits regular reagent rows from its modified-reagent allocation table. The existing craft preflight rejected that table as incomplete despite available Copper Bars. The craft boundary supplies required regular rows before the existing complete-plan validation. |
| World map | **VERIFIED:** `WaypointLocationDataProvider.lua:33,57,64–100` refreshes pins on the documented event. The stored waypoint previously changed without a notification. The provider reads the actual cursor position, not the x/y arguments to its canvas handler; the regression supplies physical input coordinates. |
| Pet Journal | **VERIFIED:** the selected `Blizzard_PetCollection.lua` and XML call legacy name, favorite, pickup, loadout and filter producers. The model now owns these mutations and sends its documented list-update event. **INFERRED:** default visibility, name acceptance, favorite ordering, loadout eligibility/exchange, and cursor transition details. |
| Toy Box | **VERIFIED:** `Blizzard_ToyBox.lua:109–119,143–158` reads visibility flags and refreshes on `TOYS_UPDATED`. Visibility now participates in the same catalog projection as search and category filters. |
| Currency | **VERIFIED:** the original selected Honor row (ID 1792) toggles its flag, icon and backpack membership both ways; Valorstones (ID 2245) is a separate watched row and also toggles correctly. Reading backpack index 1 after clicking Honor did not test Honor's membership. No currency implementation change was needed. |

## Sources

- [Hunter Stable slot transfers](../../specs/stable-pet-info.md)
- [Crafting reagent contracts](../../specs/crafting-reagent-contracts.md)
- [Map user waypoints](../../specs/c-map-user-waypoint.md)
- [Pet Journal mutations](../../specs/retail-pet-journal-mutations.md)
- [Toy Box filtering](../../specs/toy-box-filtering.md)
- [Currency watch mutations](../../specs/currency-watched-mutations.md)
- [`tests/retail_ui_audit10.rs`](../../../tests/retail_ui_audit10.rs) — original routes and two-value observations.

## See Also

- [[consumer-selection-and-red-proof]] — original consumer qualification.
- [[retail-visible-ui-audit9]] — earlier producer boundaries.
