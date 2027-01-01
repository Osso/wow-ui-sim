# Retail Guild faction group

Retail `GetGuildFactionGroup()` publishes the player's faction-group classification. The flags come from the race rows of the client data. This page describes the state model; the [contract](../../specs/guild-faction-group.md) lists the required behavior.

## Content

**VERIFIED (pr46-49-decomp-answers.md §R88ap part A section 2, Retail 12.1.5.70688):** The native getter returns zero values when its player-object accessor returns no object. With an object, it returns one number and does not test guild membership. It follows the race row's linked key to a `FactionTemplate` row. Missing either row returns -1. For a found row, flag 4 returns 0 first, then flag 2 returns 1, then flag 1 returns 0; no listed flag returns -1.

`race_faction_flags` gives the race ID and the `FactionTemplate` flags for the file name of the player's race: from the race inputs of character creation on Retail, PTR and Forever, from the Classic race catalog on Mists, Era and Anniversary. `PlayerState.guild_faction_group_flags` holds the flags of the admin function by race ID; they win. `player.race_index` is an index into `RACE_DATA`, not a race ID. `player.present` models the absent-object path (INFERRED).

**UNKNOWN:** The native conditions that make the player-object accessor unavailable.

**VERIFIED (Retail 12.1.5.70783 consumer bytes):** `Blizzard_Communities/GuildNews.lua:35` selects `UI-Calendar-Event-PVP01` for result 0 and `UI-Calendar-Event-PVP02` for every other result. This consumer choice does not redefine the native numeric classification.

**VERIFIED (Retail 12.1.5.70783 runtime):** The unchanged GuildNews consumer test passes for synthetic Orc/Human flags, a missing race row, and flags 4|2 priority. The constant-1 producer and the `UnitFactionGroup(...) == "Horde"` shortcut both fail at the consumer assertion; their overlay hashes are recorded in the task handoff.

## Sources

- [Contract](../../specs/guild-faction-group.md) — public behavior and test coverage.
- `pr46-49-decomp-answers.md`, §R88ap part A section 2 — native behavior evidence; this handoff file is not part of the repository.
- `Blizzard_Communities/GuildNews.lua:35` — original Retail texture consumer.
- `src/lua_api/globals/real/player_identity.rs` — Retail producer.
- `crates/sim-base/src/lua_api/state_types/character_world.rs` — flags of the admin function.
- `tests/blizzard_communities_loads.rs` — original-consumer coverage.

## See Also

- [[lua-api]] — global registration and Lua API behavior.
