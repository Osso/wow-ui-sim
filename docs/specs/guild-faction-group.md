# Retail `GetGuildFactionGroup`

`GetGuildFactionGroup()` returns the player's native faction-group classification for Retail 12.1.5. The public contract is the race-to-`FactionTemplate` flag lookup. See the [Guild faction group system page](../wiki/systems/guild-faction-group.md) for the simulator model.

## What it must do

- [x] **VERIFIED (pr46-49-decomp-answers.md §R88ap part A section 2, Retail 12.1.5.70688):** Return zero Lua values when the player-object accessor has no object; otherwise return one number.
- [x] **VERIFIED (pr46-49-decomp-answers.md §R88ap part A section 2, Retail 12.1.5.70688):** Look up the player's race row and its linked `FactionTemplate` row. Return `-1` when either row is absent.
- [x] **VERIFIED (pr46-49-decomp-answers.md §R88ap part A section 2, Retail 12.1.5.70688):** For a found template row, flag 4 has priority and returns 0; otherwise flag 2 returns 1; otherwise flag 1 returns 0; otherwise return -1.
- [x] **VERIFIED (pr46-49-decomp-answers.md §R88ap part A section 2, Retail 12.1.5.70688):** Do not test guild membership.
- [x] **VERIFIED (Retail 12.1.5.70783 `Blizzard_Communities/GuildNews.lua:35`):** GuildNews selects `UI-Calendar-Event-PVP01` only when the result is 0; every other result selects `UI-Calendar-Event-PVP02`.
- [x] **VERIFIED (DB2 exports `ChrRaces`, `FactionTemplate`):** The flags come from `ChrRaces.FactionID` and `FactionTemplate.FactionGroup` of the client's own build: Retail, PTR, Forever, Mists, Era. Anniversary uses the Era rows. Alliance races have 3, Horde races 5, the neutral Pandaren 1.
- [x] The flags of `A_Admin.SetGuildFactionGroupFlags(raceID, flags)` replace the client's flags of that race.
- [x] **INFERRED:** A Pandaren who joined a faction has the flags of race 25 (Alliance, 3) or 26 (Horde, 5).

Human gives 1, Orc 0 and the neutral Pandaren 0. On Forever, Blood Elf and Pandaren have no `FactionTemplate` row and give -1.

## How it works

- [Guild faction group system](../wiki/systems/guild-faction-group.md)
- [Lua API architecture](../lua-api.md)

## Implementation inventory

- `src/lua_api/globals/real/player_identity.rs` — Retail global and flag-order classification.
- `src/c_api/c_character_creation/{race_catalog,classic_glue/catalog}.rs` — race rows of the client (`race_faction_flags`).
- `crates/sim-base/src/lua_api/state_types/character_world.rs` — race-to-flag rows of the admin function.
- `src/lua_api/globals/admin.rs` — test/admin input setter for race flags.

## Tests asserting this spec

- `tests/admin_pvp_guild_api.rs` — race rows of each client, joined faction, flag order, missing rows and absent player object.
- `tests/blizzard_communities_loads.rs::guild_news_pvp_texture_uses_player_faction_group` — original GuildNews consumer.
- `tests/blizzard_communities_loads.rs::wrong_guild_faction_group_producers_fail_guild_news_assertions` — callable-wrong producer controls.

## Known gaps (current cycle)

- [ ] A race name selects its first row: Dracthyr gives the Alliance row 52 and Earthen the Horde row 84.
- [ ] The Era catalog has only the playable races, so the Goblin row gives -1 there.
- [ ] The native conditions that make the player-object accessor unavailable are unknown.

## Out of scope

- INFERRED: Mists, Era and Anniversary read the same model. Wrath does not have the function.
