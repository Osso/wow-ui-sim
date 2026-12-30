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

Tests: `crates/sim-data/src/garrison_followers.rs`, `crates/sim-data/src/garrison_missions.rs`, `crates/sim-data/src/garrison_buildings.rs`, `crates/sim-data/src/garrison_shipments.rs`.
