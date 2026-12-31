# Flight master on Mists, Era and Anniversary

The stock `TaxiFrame` of these clients (`Blizzard_UIPanels_Game/{Shared,Classic}/TaxiFrame.lua`) over the same model as the [other clients](forever-taxi-travel.md).

- [x] The taxi globals of the stock window (`SetTaxiMap`, `NumTaxiNodes`, `TaxiNodeGetType`, `TakeTaxiNode`, `CloseTaxiMap` and the others) exist.
- [x] `A_Admin.OpenFlightMaster(nodeID)` opens the window at a `TaxiNodes` row with the flight masters of the client's own tables. Anniversary runs as 1.15.9 and reads the Era tables.
- [x] The map texture is the last `UiMapArtTile` of the `UiMapXMapArt` row of the taxi `UiMap` (`System` 1), on all clients (`data/taxi_map_art.tsv`; VERIFIED on Mists, Retail and Forever; phase 0 INFERRED).
- [x] A node is at the place that the `UiMapAssignment` row of this map gives for its world position, without `FlightMapOffset`. `TaxiNodePosition` counts y from the top; the stock window draws a node at `(1 - y)` of the map height from the bottom.
- [x] Slots follow the node ID.
- [x] A direct path is the route, else the shortest total length of the `TaxiPathNode` points (INFERRED: in three dimensions), only through learned nodes. The fare is the sum of the `TaxiPath.Cost` values.
- [x] `TaxiNodeGetType` tests `CURRENT`, `NONE`, `DISTANT` (on the map, not learned), `UNREACHABLE` (learned, no route), `REACHABLE`. The nodes of the player's faction are on the map and learned (INFERRED); the second argument of `OpenFlightMaster` names unlearned ones.
- [x] A flight takes the fare, closes the window and sends `PLAYER_MONEY`, `TAXIMAP_CLOSED`, `PLAYER_CONTROL_LOST` at the next timer boundary (INFERRED order).
- [x] With too little money `UI_ERROR_MESSAGE` comes with number and text; the window stays open. The client raises it itself.
- [ ] The simulator does not end a flight, and it does not apply a reputation discount. Conditions of nodes (`ConditionID`) are not evaluated.

Evidence: clean-room answer 653, VERIFIED on Mists 5.5.4; all of it is INFERRED for Era and Anniversary.

Data: `data/taxi_network/{era,mists}.tsv` and `data/taxi_map_art.tsv`, made by `tools/gen_taxi_network.py`. Tests: `tests/classic_flight_master.rs`, `src/c_api/c_taxi_map/network.rs`.
