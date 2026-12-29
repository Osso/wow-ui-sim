# Garrison state

`C_Garrison` reads and changes one garrison state. Plan and order of the groups: followers with abilities, missions, buildings, work orders, recruiter.

## Clients

- [ ] Retail and PTR have the client tables of followers and abilities (`Garr*`), with the same rows in 12.1.5.70783 and 12.1.7.70493. VERIFIED: the generator compares them and stops when they differ.
- [ ] Forever (1.60.1.70707) has none of these tables in the table export; its functions follow clean-room answer 523. Mists does not register `C_Garrison` (answer 385). INFERRED for Wrath, Era and Anniversary: they have none, because the garrison came with a later expansion.

## Follower catalogue

- [ ] `tools/gen_garrison_followers.py` writes `crates/sim-data/data/garrison_followers.tsv`; its help lists the columns. `tools/garrison_rows.py` and `crates/sim-data/src/garrison_rows.rs` are the writer and the reader of all garrison catalogues. `sim_data::garrison_followers::CATALOGUE` reads it once, on first use.
- [ ] A follower has a side for the Horde and one for the Alliance: creature, name, race, class, icon, source text and abilities. Faction index 0 is the Horde. VERIFIED: follower 159 is an Elemental Shaman with Hex for index 0 and a Marksmanship Hunter with Counter Shot for index 1.
- [ ] The name of a follower is the name of its creature in the table `Creature`. INFERRED: `GarrFollower` has no name column.

Tests: `crates/sim-data/src/garrison_followers.rs`.
