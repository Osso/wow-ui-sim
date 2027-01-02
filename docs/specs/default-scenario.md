# Shipped character scenario

A normal `wow-sim` game startup supplies a populated example world before Blizzard addons load. These are synthetic scenario observations, not claims about native initial state. Library API environments continue to use their independent minimal fixtures; an imported server snapshot remains authoritative for fields it supplies.

## What it must do

- [ ] Retail starts connected, with distinct Battle.net friends, character friends, guild roster and guild club identity.
- [ ] Retail starts with faction standings and descriptions, including major faction renown progress and the current Delves and Prey encounter journeys.
- [ ] Retail starts with purchased character bank tabs containing items, named player bags, merchant stock and prices, and several inbox messages.
- [x] The Great Vault World thresholds and sorted progress describe the same authored completions (three tier-eight runs), not a reconstructed distribution or native observation. The native activity tier ID is UNKNOWN.
- [ ] Mists starts with the factions of its own client table and sample standings: see [Mists reputation data](mists-reputation-fixture.md).
- [ ] The seeded character is level 70, or the level cap of a client that ends below it (`DEFAULT_MAX_PLAYER_LEVEL`: Era and Anniversary 60, where `IsPlayerAtEffectiveMaxLevel` is then true). `GetMaxPlayerLevel` and `GetMaxLevelForExpansionLevel` give the cap of the client, not the Lua global `MAX_PLAYER_LEVEL`, which Vanilla `ReputationFrame.lua` sets to 0. Test: `player_level_cap_is_the_cap_of_the_client`.
- [ ] Retail starts at the Midnight level cap (90), with current Raid Finder wings, weekly activity and Mythic+ run history data.
- [ ] An admitted connected LFD lock request produces the original lock-info-received event on a later timer tick. Player and party requests before the same tick coalesce; later requests can produce a new reply. No lock data is fabricated (INFERRED). The reply sends `LFG_LOCK_INFO_RECEIVED`, then `LFG_UPDATE_RANDOM_INFO`.
- [ ] Each world entry requests the player locks before PLAYER_ENTERING_WORLD, without the throttle and without the party request (VERIFIED on Mists and Retail, clean room answer 645). Its reply comes after PLAYER_ENTERING_WORLD (INFERRED). Without a connection there is no reply.
- [ ] `RequestLFDPlayerLockInfo` and `RequestLFDPartyLockInfo` return true if the throttle admits the call, else false: one call in 1 s and two in 10 s, in fixed windows, separate for the player and the party. The 1 s window is used up also when the 10 s window refuses (VERIFIED on Mists and Retail; seconds INFERRED)
- [ ] WoW Forever has the shared social and mailbox scenario, a level 20 character in Westfall and the reputation list of an Alliance character (names, headers and texts of `Faction.csv` 1.60.1.70707; standings are a scenario choice). Its bank is empty: the stock `BankFrame` runs `SetTab(1)` in `OnLoad` and fails at `BankFrameTemplates.lua:1091` when purchased tabs exist before the login. Expansion-specific Retail data is not introduced there.

## How it works

- [Runtime inputs](../runtime-inputs.md)

## Retail scenario provenance

Pinned 12.1.5.70688 DB2 extracts and source hashes are stored under `data/blizzard/db2/retail-12.1.5.70688/`: `reputation-description-source.tsv`, `journey-faction-seed-source.tsv`, `merchant-npc-seed-source.tsv` and `profession-action-source.tsv`. Character progress and vendor identity are scenario choices, not live server observations. Journey classification and profession action membership are INFERRED from the selected original Blizzard consumers and pinned data.

## Implementation inventory

- `crates/sim-base/src/lua_api/state/shipped_scenario.rs`: example state populated through existing Rust models.
- `src/bin/wow_sim/startup.rs`: game launch selects the populated scenario before addon loading; library constructors do not select it.

## Tests asserting this spec

- `src/bin/wow_sim/startup.rs`: original Retail Friends, Communities, Mail, Reputation, and Bank consumers on normal startup.

## Known gaps (current cycle)

- [ ] A merchant with supplied identity publishes its name and creature GUID while the interaction is open. The pinned Harggan display lacks a static 2D portrait (CreatureDisplayInfo portrait texture ID 0); a native rendered portrait remains outside the 2D model.
- [ ] Secondary bag portraits require full equipped-item texture metadata; container and equipment IDs are supplied.
- [ ] Friends list row text binding is a separate UI/model issue.
- [ ] Great Vault activity rows omit `rewards` and the original consumer cannot complete its refresh.
- [ ] Mythic+ season availability and running-instance state are not independently modeled; the endgame tab stays disabled.
- [ ] Retail cap APIs and the scenario character agree at 90; the previous expansion remains 80. The display expansion is Midnight (11). Forever and Classic retain their existing cap projections.

## Out of scope

Native behavior changes, modification of Blizzard UI and third-party addons, and inferred data for unsupported profiles.
