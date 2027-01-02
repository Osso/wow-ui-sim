# Flight master on Mists, Era and Anniversary

The stock `TaxiFrame` of these clients (`Blizzard_UIPanels_Game/{Shared,Classic}/TaxiFrame.lua`) over the same model as the [other clients](forever-taxi-travel.md).

- [x] The taxi globals of the stock window (`SetTaxiMap`, `NumTaxiNodes`, `TaxiNodeGetType`, `TakeTaxiNode`, `CloseTaxiMap` and the others) exist.
- [x] `A_Admin.OpenFlightMaster(nodeID)` opens the window at a `TaxiNodes` row with the flight masters of the client's own tables. Anniversary runs as 1.15.9 and reads the Era tables.
- [x] The map texture is the last `UiMapArtTile` of the `UiMapXMapArt` row of the taxi `UiMap` (`System` 1), on all clients (`data/blizzard/taxi_map_art.tsv`; VERIFIED on Mists, Retail and Forever; phase 0 INFERRED).
- [x] A node is at the place that the `UiMapAssignment` row of this map gives for its world position, without `FlightMapOffset`. `TaxiNodePosition` counts y from the top; the stock window draws a node at `(1 - y)` of the map height from the bottom.
- [x] Slots follow the node ID.
- [x] A direct path is the route, else the shortest total length of the `TaxiPathNode` points (INFERRED: in three dimensions), only through learned nodes. The fare is the sum of the `TaxiPath.Cost` values.
- [x] `TaxiNodeGetType` tests `CURRENT`, `NONE`, `DISTANT` (on the map, not learned), `UNREACHABLE` (learned, no route), `REACHABLE`. The nodes of the player's faction are on the map and learned (INFERRED); the second argument of `OpenFlightMaster` names unlearned ones.
- [x] A flight takes the fare, closes the window and sends `PLAYER_MONEY`, `TAXIMAP_CLOSED`, `PLAYER_CONTROL_LOST` at the next timer boundary (INFERRED order).
- [x] With too little money `UI_ERROR_MESSAGE` comes with number and text; the window stays open. The client raises it itself.
- [x] A flight ends after the total length of its paths at 30 yards a second (INFERRED: the median over more than 1,300 direct flights that the InFlight addon has measured is 29.9 to 30.0; the client has no speed, answer 654). The player is then at the world position of the node: map, position, zone and subzone change. `ZONE_CHANGED_NEW_AREA` or `ZONE_CHANGED` comes before `PLAYER_CONTROL_GAINED` (INFERRED).
- [x] The landing is state, not a timer: `src/c_api/c_taxi_map/flight.rs` compares it with the clock on each frame, for a UI reload clears all timers.
- [x] The area of a node is the one of the terrain, or the zone with the name of the node (INFERRED), for the terrain does not name a city that is a building.
- [ ] A flight to a node that the host supplied (`SetTaxiMapNodes`) has no length and does not end by itself.
- [x] `TaxiRequestEarlyLanding` ends the flight at the next node of its route (INFERRED; the client only asks the server, answer 654).
- [ ] No reputation discount; conditions of nodes (`ConditionID`) are not evaluated. The zone does not change along the way.

Evidence: clean-room answer 653, VERIFIED on Mists 5.5.4; all of it is INFERRED for Era and Anniversary.

Data: `data/blizzard/taxi_network/{era,mists}.tsv` and `data/blizzard/taxi_map_art.tsv`, made by `tools/gen_taxi_network.py`. Tests: `tests/classic_flight_master.rs`, `crates/sim-quests/src/c_api/c_taxi_map/network.rs`.
