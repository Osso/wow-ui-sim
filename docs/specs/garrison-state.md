# Garrison state

`C_Garrison` reads and changes one garrison state. Plan and order of the groups: followers with abilities, missions, buildings, work orders, recruiter.

## Clients

- [ ] Retail and PTR have the client tables of followers and abilities (`Garr*`), with the same rows in 12.1.5.70783 and 12.1.7.70493. VERIFIED: the generator compares them and stops when they differ.
- [ ] Forever (1.60.1.70707) has none of these tables in the table export; its functions follow clean-room answer 523. Mists does not register `C_Garrison` (answer 385). INFERRED for Wrath, Era and Anniversary: they have none, because the garrison came with a later expansion.

## Follower catalogue

- [ ] `tools/gen_garrison_followers.py` writes `crates/sim-data/data/garrison_followers.tsv`; its help lists the columns. `tools/garrison_rows.py` and `crates/sim-data/src/garrison_rows.rs` are the writer and the reader of all garrison catalogues. `sim_data::garrison_followers::CATALOGUE` reads it once, on first use.
- [ ] A follower has a side for the Horde and one for the Alliance: creature, name, race, class, icon, source text and abilities. Faction index 0 is the Horde. VERIFIED: follower 159 is an Elemental Shaman with Hex for index 0 and a Marksmanship Hunter with Counter Shot for index 1.
- [ ] The name of a follower is the name of its creature in the table `Creature`. INFERRED: `GarrFollower` has no name column.

## Mission catalogue

- [ ] `tools/gen_garrison_missions.py` writes `garrison_missions.tsv`: missions with their texts, costs, times and chances, their encounters, and the mechanics of the encounters. `sim_data::garrison_missions::CATALOGUE` reads it on first use.
- [ ] An encounter of a mission is one encounter or an encounter set, never both (VERIFIED in the rows). Which member of a set a mission gets comes from the server (INFERRED).
- [ ] Encounters that no mission uses are left out. The table export has no `GarrMissionReward`; INFERRED: the rewards of a mission come from the server.

## Building catalogue

- [ ] `tools/gen_garrison_buildings.py` writes `garrison_buildings.tsv`: buildings, the plots that they fit on, specializations, and the plots and the map of each site level. `sim_data::garrison_buildings::CATALOGUE` reads it on first use.
- [ ] A building has a name and a texture kit for each faction: building 8 is the War Mill of the Horde and the Dwarven Bunker of the Alliance.

## Work-order catalogue

- [ ] `tools/gen_garrison_shipments.py` writes `garrison_shipments.tsv`: containers and their orders. `sim_data::garrison_shipments::CATALOGUE` reads it on first use.
- [ ] The cost of an order is the items and currencies that its spell takes (`SpellReagents`, `SpellReagentsCurrency`). INFERRED: the order rows have no cost columns.

## Buildings

Evidence: answer 523-C. The rows are VERIFIED unless a line says INFERRED or UNKNOWN. Code: `src/c_api/c_garrison_landing_page/{architect,buildings}.rs`; host input: `A_Admin.SetGarrisonArchitectSnapshot`.

- [ ] Retail, PTR and Forever register the functions of `buildings.rs`. Forever has no catalogue, so each building read gives its absent result.
- [ ] A building with an ID of the snapshot has the values of the snapshot; each other one comes from the catalogue. `GetBuildingInfo` has 17 results, `GetOwnedBuildingInfo` 25, `GetBuildingUpgradeInfo` 10; an unknown building or an empty plot gives nothing.
- [ ] The next level is the row with the same garrison type and building type.
- [ ] The two lists of specializations are empty. `GetBuildingSpecInfo`, `SetBuildingSpecialization` and `GetBuildingLockInfo` do and return nothing. INFERRED: the lists are empty because the original panel cannot show a specialization without its text.
- [ ] A new building is under construction from its start time for the build duration, then waits for its activation. An active building has 0 seconds left.
- [ ] `IsOnGarrisonMap` reads the flag of the instance map. INFERRED: `IsOnShipyardMap` compares the subzone with the areas 7703 and 7706.
- [ ] INFERRED: `HasGarrison` is true for the type of the landing page, a type with a minimap record, and type 2 with an architect snapshot.
- [ ] `CloseArchitect` and `CloseTalentNPC` close the interactions 30 and 35. INFERRED: they send `GARRISON_ARCHITECT_CLOSED` and `GARRISON_TALENT_NPC_CLOSED`.
- [ ] INFERRED: the simulated server answers each request at once. It builds when the building fits on the plot, the plan is known, the player can pay and the building is the next level of its kind. It refunds a cancelled construction. A refused request changes nothing and sends no event.
- [ ] INFERRED: `GARRISON_BUILDING_PLACED(plot, isNew)`, `GARRISON_BUILDING_REMOVED(plot, building)` and `GARRISON_BUILDING_ACTIVATED(plot, building)` follow the arguments that the original architect reads. A swap sends `PLACED` or `REMOVED` for each of the two plots.
- [ ] INFERRED: `UpgradeGarrison` needs `canUpgrade`, pays the shown cost and takes map, plots and next cost from the next level of the same site.
- [ ] INFERRED: `SetUsingPartyGarrison(true)` succeeds only while a visit is available.

## Work orders

Evidence: answer 523-D. The rows are VERIFIED unless a line says INFERRED or UNKNOWN. Code: `src/c_api/c_garrison_shipments.rs`; host inputs: `docs/admin-api/garrison-missions.md`.

- [ ] Retail, PTR and Forever register the 17 functions, `RequestLandingPageShipmentInfo` and `CloseTradeskillCrafter`. Forever has no catalogue, so each read gives its absent result.
- [ ] The landing page shows the copy of the last `RequestLandingPageShipmentInfo`: orders that are ready, all orders, start and duration of the running one. Only the text for the time left follows the clock. The answer to the request is `GARRISON_LANDINGPAGE_SHIPMENTS`.
- [ ] A building row has name, picture and capacity without an order, and all 13 values with one. A follower or loose container without an order gives nothing.
- [ ] INFERRED: a building uses the container of the player's faction with the same building type, else the one for both factions. Its capacity is the number in the text of the owned building ("up to 14 work orders"), or the capacity of the container when that is larger.
- [ ] INFERRED: the orders of one container run one after the other; an order stays pending until the player collects it.
- [ ] The NPC reads need an open work-order NPC. Without one `GetNumPendingShipments` gives nothing, and the reagent and currency counts are 0.
- [ ] `RequestShipmentInfo` is answered with `SHIPMENT_CRAFTER_INFO(1, orders, limit, 0, plotInstanceID)`. `RequestShipmentCreation(count)` pays for all orders and sends `SHIPMENT_UPDATE(true, hasFollower)`, or changes nothing when the reagents or the free places are too few (INFERRED). The simulated server answers at once (INFERRED).
- [ ] INFERRED: `CloseTradeskillCrafter` closes the interaction `ShipmentCrafter` and sends `SHIPMENT_CRAFTER_CLOSED`, as `CloseArchitect` does for its own.
- [ ] UNKNOWN: the number limits of the request counters (the simulator has none), result 6 of `GetPendingShipmentInfo` (0), the adjustment of currency costs (none), the rule of `IsOnShipmentQuestForNPC` (false), and flag bit 1 that stops the capacity bonus.

Tests: `crates/sim-data/src/garrison_followers.rs`, `crates/sim-data/src/garrison_missions.rs`, `crates/sim-data/src/garrison_buildings.rs`, `crates/sim-data/src/garrison_shipments.rs`, `tests/garrison_shipments.rs`, `tests/garrison_buildings.rs`.
