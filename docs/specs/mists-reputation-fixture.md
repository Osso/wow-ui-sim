# Mists reputation data

The Mists reputation list of the game scenario, and the `C_Reputation` members of Mists. The [legacy list globals](mists-legacy-reputation-list.md) have their own contract and use the same state.

## What it must do

- [ ] VERIFIED (Faction table of client build 5.5.4.70268): the IDs, headers, names, descriptions and reputation indices of the list. Source: `data/blizzard/factions/mists.tsv`; the table has sha256 `6d9b0bf59bac4579848d2e1800f691b1bbffb5fa39ef3d204bbb24901a98dc6f`.
- [ ] Simulator choice, not native evidence: which factions the list has. The scenario shows "Mists of Pandaria", "Cataclysm" and the cities of the side of the player. The sample list leaves out the factions below a second header, for example The Tillers and The Anglers.
- [ ] Sample data of the simulator, not native evidence: every standing, and Golden Lotus as the watched faction.
- [ ] INFERRED: headers are in descending order of `Expansion`. Factions of a header are in order of their names.
- [ ] INFERRED: a faction can be at war unless bit 16 of `ReputationFlags_0` is set.
- [ ] VERIFIED (clean room answers 148 and 174, client build 5.5.4.70631): `C_Reputation` has no list, selection, sort or watch setter members. It has the members in the next points, and the paragon and major faction queries.
- [ ] VERIFIED (answer 174): `GetWatchedFactionData` returns the row that the player watches. A `SetWatchedFactionIndex` call changes it [after the call](mists-legacy-reputation-list.md). Without a watched faction it returns one explicit nil.
- [ ] VERIFIED (answer 174): `GetGuildFactionData` uses faction record 1168 and returns a table also without a guild, with the name of the record, "Guild". INFERRED: the standing is then neutral, 0 of 3000. In a guild the table has the name of the guild and the sample standing of `GetGuildFactionInfo` (exalted, 1000 of 1000).
- [ ] VERIFIED (answer 174): `IsAccountWideReputation` is true if the `Flags` of the faction record have a bit of `0x14`; a missing record is false. VERIFIED for build 5.5.4.70268: no record has such a bit, so the result is always false. `FactionData.isAccountWide` has the same value.
- [ ] VERIFIED (answer 174): `RequestFactionParagonPreloadRewardData` returns nothing and sends nothing without paragon data. VERIFIED for build 5.5.4.70268: no faction record has a paragon reference.

A library environment starts with an empty list. `SimState.reputation.factions` is the input; a header owns the factions that follow it.

## How it works

- [Legacy list](mists-legacy-reputation-list.md)
- [Shipped scenario](default-scenario.md)

## Implementation inventory

- `tools/gen_classic_factions.py`: makes `data/blizzard/factions/mists.tsv` and `mists-flags.tsv` from the client table.
- `src/c_api/mists_faction_catalog.rs`: the records.
- `crates/sim-quests/src/c_api/mists_reputation.rs`: the `C_Reputation` members.
- `crates/sim-base/src/lua_api/state/shipped_scenario/mists_reputation.rs`: the default list and the sample standings.

## Tests asserting this spec

- `tests/mists_r21_reputation.rs`: the default list in the original panel, and the namespace.
- `tests/mists_character_reputation_panels.rs`: the original reputation bar.

## Known gaps (current cycle)

- Answer 174: `GetGuildFactionData` is nil if the record is missing, or if it has flag `0x04` and is not in the header list. Record 1168 has flags 0, so the second condition is not coded.
