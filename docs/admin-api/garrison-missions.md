# Garrison missions

### `A_Admin.SetGarrisonCombatAllyMission(followerTypeID, missionID)`

Selects the combat-ally mission returned by `C_Garrison.GetCombatAllyMission(followerTypeID)` on Retail and WoW Forever.

- `followerTypeID` must be an unsigned integer.
- `missionID` must identify a mission already supplied with `A_Admin.SetGarrisonMissions` for that follower type. Pass `nil` to clear the selection.
- The default is no selected combat-ally mission. An unknown or mismatched mission is rejected without changing state.

The pinned Garrison API documentation does not declare `GetCombatAllyMission`. INFERRED (R88g9, native evidence pending): the API returns the supplied mission record or nil, based on the selected consumer at `Blizzard_GarrisonUI/Mainline/Blizzard_GarrisonMissionUI.lua:867`, which stores the result for the Order Hall mission UI.

## Followers and missions

- `A_Admin.AddGarrisonFollower(garrFollowerID [, json])` gives the player a follower, sends `GARRISON_FOLLOWER_ADDED` and returns its ID text. The JSON object changes the values of the row: `name`, `level`, `quality`, `xp`, `weaponItemLevel`, `armorItemLevel`, `abilityIDs`, `durability`, `recentlyGained` (pairs of ability ID and server time), `isFavorite`, `isExhausted`, `isInactive`. An unknown follower ID or key is an error.
- `A_Admin.OpenGarrisonRecruiter([json])` opens the recruiter and sends `GARRISON_RECRUITMENT_NPC_OPENED(1)`. Without the argument the player may choose a preference and see new recruits. The JSON object replaces all of the state: `canGenerate`, `canSetPreference`, `preference` (`mechanicTypeID`, `traitID`), `recruits` (list of `garrFollowerID` and `abilityIDs`). An unknown key is an error.
- A mission of `A_Admin.SetGarrisonMissions` may have `startedAt` (server time) and `successChance`. With `startedAt` the time left follows the clock; without it the supplied texts and flags count.

Contract: `docs/specs/garrison-state.md`.

## Work orders

- `A_Admin.OpenGarrisonShipments(orderID, plotInstanceID)` opens the NPC of an order (`CharShipment` ID) for a building plot and sends `SHIPMENT_CRAFTER_OPENED` and `SHIPMENT_CRAFTER_INFO`.
- `A_Admin.AddGarrisonShipment(orderID [, startTime])` places an order without a cost. `startTime` is a server time; the default is now. It starts later when an order of the same container still runs.
- `A_Admin.CollectGarrisonShipments(containerID)` takes the orders that are ready and sends `GARRISON_SHIPMENT_RECEIVED`.

An unknown order ID is an error. Contract: `docs/specs/garrison-state.md`.

## Retail WoD report and architect

- `SetGarrisonHasShipyard(bool)`, `SetGarrisonFollowerCount(followerTypeID, count)`, `SetGarrisonInvasionAvailable(bool)` and `SetGarrisonFollowerAbilityCounter(followerTypeID, mechanicTypeID, icon, isSpecialization)` supply original landing-page display observations. Default ownership/availability is absent, counts are zero, and the counter map is empty. `SetGarrisonMissions` supplies the available and started/completed mission lists. These are INFERRED simulator policies, not native account defaults (R88h120).
- `SetGarrisonArchitectSnapshot(json)` supplies `level`, `mapTextureKit`, normalized `townHallX`/`townHallY`, ordered `sizes` (three `{id,name}` rows), `buildings` (`buildingID`, `sizeID`, `name`, `icon`, `description`, `rank`, `currencyID`, `currencyQty`, `goldQty`, `buildTime`, `needsPlan`), `materialUpgradeCost`, `goldUpgradeCost` and `canUpgrade`; optional `specChangeCurrency`, `specChangeCost`, `knownPlans` (building IDs), `ownedBuildings` (`buildingID`, `uiTab`, `plotID`, optional `startTime` in server time and `active`, default `true`) and `plots`. Supply before opening the architect. No stock ownership or town-hall location is inferred.

A building that `buildings` does not name comes from the catalogue of `tools/gen_garrison_buildings.py`; it needs its plan until `knownPlans` has its ID. The requests of the architect (place, upgrade, cancel, activate, swap) change this snapshot. Catalogue selection, order, plan state and report projection are INFERRED (R88h120). Contract: `docs/specs/garrison-state.md`.
