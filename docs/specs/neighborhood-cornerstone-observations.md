# Neighborhood interaction observations

## Contract

VERIFIED declarations: Retail and Forever `Blizzard_APIDocumentationGenerated/HousingNeighborhoodUIDocumentation.lua` lines 11, 42, 52, 62, 81, 91, 101, 119, 134, 144, 174, 193, 203 and 217. `HousingUISharedDocumentation.lua` lines 46, 120 and 135 define the record fields. `CornerstonePurchaseMode` is declared in the former file; `PurchaseHouseDisabledReason` is supplied as its documented enum, not a boolean.

INFERRED simulator contract: `A_Admin.SetHousingNeighborhoodState(json)` replaces an observation. It accepts the optional `cornerstone` object, `canReturnAfterVisit` and `isOwner` booleans, and `plots` array. A cornerstone contains `house` (documented HouseInfo), `neighborhood` (documented NeighborhoodInfo), `purchaseMode`, `discountedMovePrice` (signed), `moveCooldownTime`, `previousHouseIdentifier`, `cantPurchaseReason`, `plotAvailable`, and `plotOwned`. Each plot contains `plotID`, `plotDataID`, `name`, `x`, `y`, `ownerType`, optional `plotCost` and optional `ownerName`. Query results are independent snapshots; no input invents a purchase, charge or teleport.

INFERRED: `OnCornerstoneClosed` invalidates the current interaction without changing neighborhood ownership, visit or map observations. Without an interaction, the cornerstone-only queries return nil (the two plot predicates return false). Unconfigured visit/owner observations are false, the map is empty, and a missing plot name is an empty string. A map record includes a Vector2D position.

VERIFIED consumer selection: the Retail standard TOCs for HousingCornerstone, HousingEventHandler, HousingBulletinBoard and HousingDashboard select the original consumer code; SharedMapDataProviders_Mainline selects NeighborhoodMapDataProvider through the Retail WorldMap. Forever declares the same API but its Camelot game type excludes the standard housing consumers. Shared tests therefore preserve the supplied API contract without claiming original Forever UI coverage.

UNKNOWN: native source of observations, enum selection policy, cooldown timing/derivation, scope of closure, permissions and name rules for an unknown plot, server purchases and travel. These must be supplied by a future native/service-backed model rather than calculated using guessed constants.
