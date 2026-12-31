# Flight master on Mists, Era and Anniversary

The stock `TaxiFrame` of these clients (`Blizzard_UIPanels_Game/{Shared,Classic}/TaxiFrame.lua`) over the same model as the [other clients](forever-taxi-travel.md).

- [x] The taxi globals of the stock window (`SetTaxiMap`, `NumTaxiNodes`, `TaxiNodeGetType`, `TakeTaxiNode`, `CloseTaxiMap` and the others) exist.
- [x] `A_Admin.OpenFlightMaster(nodeID)` opens the window at a `TaxiNodes` row with the flight masters of the client's own tables. Anniversary runs as 1.15.9 and reads the Era tables.
- [x] The map picture is `TaxiMap<world map ID>` of the taxi `UiMap` (`System` 1). A node is at the place that the `UiMapAssignment` row of this map gives for its world position (INFERRED). `TaxiNodePosition` counts y from the top; the stock window draws a node at `(1 - y)` of the map height from the bottom.
- [x] The fare is the sum of the `TaxiPath.Cost` values of the route. The route has the lowest fare, then the fewest hops (INFERRED).
- [x] All flight masters of the player's faction on the map are known; one without a route from here has the type `UNREACHABLE` (INFERRED). Slots follow the node ID (INFERRED).
- [x] A flight takes the fare, closes the window and sends `PLAYER_MONEY`, `TAXIMAP_CLOSED`, `PLAYER_CONTROL_LOST` at the next timer boundary (INFERRED order).
- [x] With too little money `UI_ERROR_MESSAGE` comes with number and text; the window stays open (INFERRED).
- [ ] The simulator does not end a flight, and it does not apply a reputation discount.

Data: `data/taxi_network/{era,mists}.tsv`, made by `tools/gen_taxi_network.py`. Tests: `tests/classic_flight_master.rs`, `src/c_api/c_taxi_map/network.rs`.
