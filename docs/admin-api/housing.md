# Housing scenario inputs

Scenarios of every client except Wrath can supply the player-owned house list used by `C_Housing.GetPlayerOwnedHouses`:

```lua
A_Admin.SetPlayerOwnedHouses({
    { plotID = 101, houseName = "North House", houseGUID = "House-101" },
    { plotID = 202, houseName = "South House", houseGUID = "House-202" },
})
A_Admin.SetPlayerOwnedHouses({}) -- clear the supplied list
```

Each array entry uses the documented `HouseInfo` fields. `plotID` is required; all other fields are optional. The setter replaces the list and does not fire an event. Each `GetPlayerOwnedHouses()` call queues its own `PLAYER_HOUSE_LIST_UPDATED(houseInfos)` event for a later timer tick. Requests return no values. Delivery timing and service behavior are **INFERRED (R88fj; native evidence pending)**; the event payload and `HouseInfo` field shape follow the pinned API documentation.

This is supplied scenario state, not an ownership service or a claim about live character data.

## Expansion access

`A_Admin.SetAccountExpansionLevel(level)` (Retail, PTR and Forever) supplies the expansion that the account owns; `nil` restores the default, the current expansion of the client. `GetAccountExpansionLevel`, `CanUpgradeToCurrentExpansion` and `C_Housing.HasHousingExpansionAccess` read it. VERIFIED (clean-room answer 566): housing access needs level 11 on each of these clients. The default account level is a simulator choice: 11 on Retail and PTR, which gives access, and 0 on Forever, which gives no access. The setter fires `UPDATE_EXPANSION_LEVEL`.

## Placed decor

`A_Admin.SetHousingPlacedDecor(json)` (Retail, PTR and Forever) replaces the decor pieces that stand in the house. The house starts empty. `{}` clears it. The setter fires no event and ends an unsaved movement or dye preview.

```lua
A_Admin.SetHousingPlacedDecor([[{
  "records":[{"decorGUID":"Decor-1","decorID":1001,"name":"Chair","isLocked":false,
    "canBeCustomized":true,"canBeRemoved":true,"isAllowedOutdoors":true,"isAllowedIndoors":true,
    "isRefundable":false,"dyeSlots":[],"dataTagsByID":{},"size":66}],
  "selected":"Decor-1","hovered":null
}]])
```

A record has all fields of `HousingDecorInstanceInfo` except `canAttachPet`, which has its own model. Each `decorGUID` is unique; `selected` and `hovered` are optional and must name a record. `"isPreview":true` (default false) makes a record a piece that the player tries before he buys it: `GetNumPreviewDecor` counts it, and `GetNumDecorPlaced` and `GetAllPlacedDecor` leave it out.

## Neighborhood initiative observations

`A_Admin.SetNeighborhoodInitiativeTask(neighborhoodGUID, taskID, taskName, completed)` replaces one task's supplied name and completion record. Neighborhood and task names must be nonempty strings, IDs positive signed 32-bit integers, and completion a boolean. Unspecified task requirements are empty. `A_Admin.SetNeighborhoodInitiativeEnabled(enabled)` supplies a boolean availability observation. Both setters are Retail/Forever-only and dispatch `NEIGHBORHOOD_INITIATIVE_UPDATED` after updating the model. The selected objective tracker listens for this event. No native task progression, account eligibility, or server event order is inferred. Forever retains its empty false availability default; Retail retains its prior absent-input result. Unknown tasks return nil.

## House Finder scenarios

Tests of every client except Wrath can supply the House Finder neighborhood list and each neighborhood's map, texture, faction-match result, and plot records:

```lua
A_Admin.SetHouseFinderNeighborhoods({
    {
        neighborhoodGUID = "Neighborhood-A",
        neighborhoodName = "Amber Vale",
        neighborhoodType = Enum.NeighborhoodType.Public,
        neighborhoodOwnerType = Enum.NeighborhoodOwnerType.None,
        suggestionReason = Enum.HouseFinderSuggestionReason.None,
        uiMapID = 41,
        textureSuffix = "amber",
        factionMatches = true,
        plots = {
            {
                mapPosition = { x = 0.2, y = 0.3 },
                ownerType = Enum.HousingPlotOwnerType.None,
                plotID = 17,
                plotCost = 1250,
            },
        },
    },
})
A_Admin.SetHouseFinderNeighborhoods({}) -- clear the supplied list
```

Each list entry supplies `neighborhoodGUID`, `neighborhoodName`, `neighborhoodType`, `neighborhoodOwnerType`, `suggestionReason`, `uiMapID`, `textureSuffix`, `factionMatches`, and `plots`. Use an empty `plots` array when a neighborhood has no plots. Each plot supplies `mapPosition` and `ownerType`; `plotID`, `plotCost`, and `ownerName` are optional. Setters replace all scenario records. `HouseFinderRequestNeighborhoods` and `RequestHouseFinderNeighborhoodData` queue their matching consumer events for a later timer tick. A delivered non-empty neighborhood list also queues the first neighborhood's `HOUSE_FINDER_NEIGHBORHOOD_DATA_RECIEVED` for the tick after it: Blizzard_HousingHouseFinder.lua:66-69 and :95-98 state that the server provides that data with the list (consumer comment VERIFIED; the separate later tick is INFERRED). `StartTutorial` follows the consumer-facing flow as **INFERRED (R88g1; native evidence pending)**. The supplied values describe a test scenario, not live neighborhood or faction data.

See the [housing service contract](../specs/c-factory-m5-services.md).

## House editor (Retail 12.0+ and WoW Forever)

- `A_Admin.SetHouseEditorStatus(statusAvailable, availability, defaultMode[, playerType])` supplies the editor gate read by `IsHouseEditorStatusAvailable` and `GetHouseEditorAvailability`, the mode that `EnterHouseEditor` requests (`1`..`6`), and the `GetHouseEditorPlayerType` result (nil when omitted).
- `A_Admin.SetHouseEditorModeAvailability(mode, result)` supplies one mode's `Enum.HousingResult` for `GetHouseEditorModeAvailability`, `ActivateHouseEditorMode` and `EnterHouseEditor`.
- `A_Admin.CompleteHouseEditorModeChange(result)` delivers the server reply to a pending request. `Enum.HousingResult.Success` makes the requested mode active and dispatches `HOUSE_EDITOR_MODE_CHANGED(mode)`; any other result keeps the active mode and dispatches `HOUSE_EDITOR_MODE_CHANGE_FAILURE(result)`.
- Without inputs every request returns `GenericFailure` (existing INFERRED default). These are scenario inputs, not native housing permissions.


### `A_Admin.SetHousingCatalogCategory(id, orderIndex, name, icon, anyStoredEntries, editorModeContext)` (Retail, PTR and Forever)

Supplies or replaces one top-level category record (no subcategories, one explicit editor-mode context). `icon` can be nil; `anyStoredEntries` is an explicit boolean. Supply before opening or reopening the original catalog. The gameplay login fixture ensures the `All` category exists; an explicit supplied All record is preserved.

### `A_Admin.SetHousingCatalogBaseEntry(json)` (Retail and Forever)

Supplies one base entry, variant 0 and its presentation record. Supply records before opening the catalog; no stock ownership or entry records are inferred.

```lua
A_Admin.SetHousingCatalogBaseEntry([[{
  "recordID":900001,"entryType":1,"name":"Fixture Lantern","isUniqueTrophy":false,
  "totalNumStored":2,"totalNumPlaced":0,"remainingRedeemable":0,
  "numStored":2,"destroyableInstanceCount":2,"iconTexture":134414,
  "placementCost":3,"firstAcquisitionBonus":0,"sourceText":"Supplied fixture","canCustomize":false
}]])
```

The example is a synthetic scenario, not native catalog evidence. `itemID` is optional. Counts are supplied independently; all other fields in the example are required. Optional fields for the filters are `isAllowedIndoors`, `isAllowedOutdoors` (default false), `categoryIDs`, `subcategoryIDs` (lists of numbers), `dataTagsByID` (`{"8":"Wood"}`), `size` and `quality`. The catalog lists only entries that are allowed indoors or outdoors, so supply one of the two.


## Layout and expert precision snapshots (Retail and WoW Forever)

- `A_Admin.SetHousingLayout(json)` replaces all layout observations. Optional keys: `room` (selected room GUID), `door` (`componentId`, `roomGuid`), `floorplan` (selected candidate room ID), `accessibleDrag` (true or false when dragging; omit when stopped), `budget` (optional record with nullable `maximum` and `spent`), `connections` (array of `[roomGUID, componentID, candidateRoomID]` triples), `rooms` (Retail, PTR and Forever: array of rooms with `roomGuid`, `recordId`, and optional `connectionCount`, `placementCost` and `quarterTurns`; a removed room gives its cost back to `spent`). Room and door selections are mutually exclusive. Use `{}` to clear the snapshot.
- `A_Admin.SetHousingPrecision(json)` replaces the active nullable submode `active` and the `restrictions` map from submode enum number to restriction enum number. An absent restriction has the documented `None` value. Use `{}` to clear the snapshot.

These are INFERRED scenario observations, not a native placement solver. See [layout selection and precision contract](../specs/housing-layout-selection.md).

### A_Admin.SetNeighborhoodBulletinReply(json)

Supplies or clears (JSON `null`) the bulletin-board response (Retail, PTR and Forever). The record has `info` (the documented `NeighborhoodInfo`), `textureSuffix`, and `members` (array of `NeighborhoodRosterMemberInfo`). The original request methods deliver `NEIGHBORHOOD_INFO_UPDATED` and `UPDATE_BULLETIN_BOARD_ROSTER` only when data is supplied. Delivery is synchronous in the simulator (INFERRED); native timing and no-data behavior are UNKNOWN (R88h129).

## Catalog market and filter inputs (Retail, PTR and Forever)

INFERRED scenario inputs, not live market policy.

```lua
A_Admin.SetHousingCartSizeLimit(3)
A_Admin.SetHousingCatalogRefundTime(Enum.HousingCatalogEntryType.Decor, 1001, math.floor(GetTime()) + 3600)
A_Admin.SetHousingCatalogRefundTime(Enum.HousingCatalogEntryType.Decor, 1001, nil) -- clear
A_Admin.SetHousingCatalogFilterGroups([=[
[{"groupID":31,"groupName":"Fixture group","tags":[{"tagID":8,"tagName":"Fixture tag","orderIndex":2,"anyAssociatedEntries":true}]}]
]=])
```

`A_Admin.SetHousingMarketProducts(json)` replaces the products and bundles of the shop service. The market starts empty, and `{}` clears it. A product needs `productID`, `decorID` and `price`; `variantIdentifier` (0), `originalPrice` (absent) and `canPreview` (true) are optional. The call fires no event.

```lua
A_Admin.SetHousingMarketProducts([=[{
  "products": [{"productID":91001,"decorID":1001,"variantIdentifier":1,"price":100}],
  "featuredProductIDs": [91001],
  "bundles": [{"productID":5001,"price":500,"decorEntries":[{"decorID":1001,"quantity":2}]}],
  "featuredBundleIDs": [5001]
}]=])
```

See the [catalog market and filter input contract](../specs/housing-catalog-market-inputs.md).

### Editor presentation observations (Retail, PTR and Forever)

INFERRED: supply these independently, then let the original editor refresh its controls. These calls do not commit placement or dye changes.

```lua
A_Admin.SetHousingPreviewModeDisabled(Enum.HouseEditorMode.BasicDecor, true)
A_Admin.SetHousingPreviewModeDisabled(Enum.HouseEditorMode.BasicDecor, false)
A_Admin.SetHousingDyeRemovalCount(5)
A_Admin.SetHousingDyeRemovalCount(0)
A_Admin.SetHousingBasicExteriorSelected(true)
A_Admin.SetHousingBasicExteriorSelected(false)
```

See [the observation contract](../specs/housing-editor-supplied-observations.md).

### Hover and budget observations (Retail, PTR and Forever)

- INFERRED: `A_Admin.SetHousingDecorPlacementBudgets(indoorMax, indoorSpent, outdoorMax, outdoorSpent)` replaces the optional nonnegative decor placement budget records. Pass nil for an unavailable observation. The public getters select the current owned context.
- INFERRED: `A_Admin.SetHousingExteriorHovered(hovered)` supplies the house exterior hover state.
- INFERRED: `A_Admin.SetHousingFixtureHovered(hovered)` supplies the exterior fixture hover state, independently of the house exterior hover state.

INFERRED: these setters supply offline observations, not a simulation of pointer hit-testing or server budget updates. See [the observation spec](../specs/housing-editor-supplied-observations.md).

### Room component observations (Retail, PTR and Forever)

- `A_Admin.SetHousingHoveredRoomComponent(json)` — INFERRED: replace the hovered `HousingRoomComponentInstanceInfo` record, or clear with JSON `null`.
- `A_Admin.SetHousingSelectedRoomComponent(json)` — INFERRED: replace the selected record of the same type, or clear with JSON `null`.

VERIFIED: `HousingCustomizeModeUIDocumentation.lua:449–465` declares the record fields. Required fields are `roomGUID`, `type`, `componentID`, `canBeCustomized`, `availableThemeSets`, `ceilingType`, and `doorType`. Optional fields are `currentThemeSet`, `currentWallpaper`, and `currentRoomComponentTextureRecID`.

See [room customization](../specs/housing-room-customization-catalog.md).
