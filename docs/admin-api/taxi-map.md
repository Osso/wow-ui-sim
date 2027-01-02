# Taxi map

`A_Admin.SetTaxiMapNodes(nodes)` supplies the flight-master nodes that `C_TaxiMap` and the legacy taxi slot globals read. Each node table requires `mapID`, `nodeID`, `name`, `atlasName`, `textureKit`, `faction` (0–2), `x`, `y`, `state` (`Enum.FlightPathState`, 0–2), `slotIndex`, `isUndiscovered`, `useSpecialIcon` and `isMapLayerTransition`. `specialIconCostString` is optional.

Optional fields for World Map projection (Retail and Forever, R88h137):

- `worldMapNodeFlag`, `worldMapConditionMet`: the supplied outcomes of the node flag and applicable condition checks. Default to `true` for supplied eligible nodes.
- `projectionMapID`, `projectionStatus`: the supplied projection result map (defaults to `mapID`) and status (defaults to 0). Zero result map or status 1 rejects the pin. `mapID` selects the canvas.
- `worldMapXOffset`, `worldMapYOffset`: display offsets, default 0. The World Map adds X and subtracts Y without clamping. The flight-master APIs keep `x` and `y` unchanged.
- `isUndiscovered` and `useSpecialIcon` supply the discovery failure and special condition outcomes. Modern World Map art is selected from these and `faction`, not from the input `atlasName`. Historical map shapes still use the supplied atlas name. `textureKit` is the host-resolved kit; native kit record lookup is not simulated.

Two optional fields feed the legacy globals:

- `cost`: the supplied nonnegative adjusted copper fare before rounding. Retail and the Classic clients round the single-precision amount to nearest-even (INFERRED rounding mode), Forever rounds the double-precision amount with half ties away from zero (VERIFIED R88h159). A valid node without `cost` reports 0. Invalid slots raise an error. The same rounded fare is used for deferred settlement.
- `routes`: an array of hops `{ sourceSlot = n, destinationSlot = m }` from the current node to this node. `GetNumRoutes`, `TaxiGetNodeSlot`, `TaxiIsDirectFlight` and `TaxiGetSrcX`/`Y`, `TaxiGetDestX`/`Y` read it. A node without `routes` has no hops.

```lua
A_Admin.SetTaxiMapNodes({
    { mapID = 14, nodeID = 901, name = "Alpha", atlasName = "TaxiNode", textureKit = "", faction = 0,
      x = 0.2, y = 0.3, state = Enum.FlightPathState.Current, slotIndex = 1, isUndiscovered = false,
      useSpecialIcon = false, isMapLayerTransition = false },
    { mapID = 14, nodeID = 902, name = "Beta", atlasName = "TaxiNode", textureKit = "", faction = 0,
      x = 0.4, y = 0.5, state = Enum.FlightPathState.Reachable, slotIndex = 2, isUndiscovered = false,
      useSpecialIcon = false, isMapLayerTransition = false, cost = 15,
      routes = { { sourceSlot = 1, destinationSlot = 2 } } },
})
```

On Mists, Era and Anniversary `A_Admin.OpenFlightMaster(nodeID, unlearnedNodeIDs)` does all of this from the client's own tables: it takes a `TaxiNodes` ID (2 Stormwind, 23 Orgrimmar), supplies each flight master of the player's faction on the same taxi map with place, fare and route, and opens the stock window. The optional array `unlearnedNodeIDs` has the nodes that the player does not know; without it all are known. An ID of the other faction or without a taxi map is an error. See [flight master on the Classic clients](../specs/classic-flight-master.md).

`A_Admin.SetTaxiMapID(uiMapID)` and `A_Admin.OpenTaxiMap(uiMapSystem)` exist on each client. Set the map ID and nodes before opening the panel. Opening fires `PLAYER_INTERACTION_MANAGER_FRAME_SHOW` and `TAXIMAP_OPENED`. The event argument selects the panel, not the map ID. The map ID selects the original FlightMap canvas; the original legacy TaxiFrame uses the art of a taxi `UiMap` (`System` 1; `data/blizzard/taxi_map_art.tsv`), for example 1463 on Forever and the Classic clients and 985 on Retail. Another map ID has no legacy texture.

`TaxiNodeGetType` tests in this order (VERIFIED, answer 653): state 0 is `"CURRENT"`, a slot with no node `"NONE"`, `isUndiscovered` `"DISTANT"`, state 2 `"UNREACHABLE"` (on Wrath `"DISTANT"`: its stock window has no other type), state 1 `"REACHABLE"`.

## INFERRED R88g9 (native evidence pending)

- `NumTaxiNodes` returns the highest supplied `slotIndex`.
- `TaxiNodeName` and `TaxiNodePosition` return no values for an empty slot.
- `TaxiIsDirectFlight` is true when the node has exactly one hop.
- Hop coordinates are the supplied `x` and `y` of the hop's source or destination node.
