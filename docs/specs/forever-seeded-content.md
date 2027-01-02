# Seeded content of WoW Forever

The simulator starts with example mounts, companions, titles, auras and renown factions. On WoW Forever each of them must exist in the client tables of 1.60.1.70707. The other clients have their own auras and mounts, which also exist in their tables; Era and Anniversary have the mounts of WoW Forever.

## What it must do

- [ ] The source has IDs and scenario values only. Mount and aura names and icons come from the spell table, companion names from the companion name table, and types, icons and titles from the row files. An ID without a row stops the start.
- [ ] Mounts: 6, 91, 107, 9, 11, 18, 21, 71, 125 and 69, in this order; 69 is not collected. All are ground mounts. The table has no source text and no description, thus both are empty.
- [ ] A mount with source type -1 passes the source filters. INFERRED: the filter menu has no row for it.
- [ ] Companions: species 39, 87, 68, 162, 341, 56, 72, 40, 47 and 757, in this order; 757 is not collected.
- [ ] Titles: 8 "Private", 9 "Corporal" and 37 "Master Angler" are known. `GetNumTitles()` is 39, the highest title mask of the table. `GetTitleName` gives nil for the other titles.
- [ ] Player buffs come from the spells 19740, 19742, 1459, 6673, 604 and 19705. The party member has buff 19740 and debuff 7386. The target has debuff 7386 (instance 1) and 1130 (instance 2). Durations and casters are scenario values. On each client a seeded aura has an aura text.
- [ ] Party members have the base mana of the client for class and level, and a scenario health that fits the level, on all clients. A new member has the level of the player, so on WoW Forever level 20 and usually 650 health.
- [ ] Renown factions: only the legacy track 2802. The table has none of the War Within and Midnight factions.
- [ ] Wardrobe: five looks for each armor type and the newest looks of each weapon type, all from the wardrobe catalog of the build, with the table IDs of the sources and looks. The fifth look of each type is not collected.
- [ ] No allied races ([allied races](allied-race-info.md)).
- [ ] No heirlooms and no warband scenes: their client tables have no rows ([availability](collections-availability.md)).
- [ ] Dungeon and raid difficulties come from the `MapDifficulty` table of 1.60.1.70707. Deadmines has difficulty 1 and no heroic difficulty; Molten Core has 9, 186 and 226. The adventure journal of Mists uses the table of 5.5.4.70268: Temple of the Jade Serpent has 1, 2, 8 and 237, Terrace of Endless Spring 3 to 7. The other Classic clients load no adventure journal.
- [ ] No customer crafting orders: an order recipe and its category exist only when the recipe table of the client has the recipe.
- [ ] No example map points: each of them has a map that must be in the map table of the client, on all clients. The points of the example events are on the maps 1339 (Warsong Gulch), 2335 (Cinderbrew Meadery) and 407 (Darkmoon Island).
- [ ] The event scheduler has no events at the start and after `RequestEvents`. The demo events name points of interest of The War Within.

## How it works

- [Client profiles](../wiki/systems/client-profiles.md)

## Implementation inventory

- `tools/gen_forever_seed_rows.py`: writes `data/blizzard/db2/wowforever-1.60.1.70707/{MountRows,BattlePetSpeciesRows,CharTitlesRows}.tsv` from the client tables.
- `crates/sim-base/src/lua_api/state_defaults/forever_seeds.rs`: mounts, companions and titles.
- `crates/sim-base/src/lua_api/game_data/seeded_auras.rs`: auras of all clients.
- `crates/sim-base/src/lua_api/start_pools.rs`: `start_health`, `start_power`; `src/lua_api/game_data.rs`: the members, with a unit test.
- `src/lua_api/game_data.rs`, `src/c_api/c_event_scheduler.rs`: empty factions and events.
- `tools/gen_wardrobe.py`: the wardrobe catalog with armor looks for WoW Forever.
- `crates/sim-base/src/lua_api/state_defaults.rs`: `default_transmog_appearances`.
- `crates/sim-quests/src/c_api/c_encounter_journal_difficulty.rs`: map difficulties.
- `src/c_api/c_customer_order_favorites/customer_browse.rs`: order recipes and categories, with a unit test.
- `crates/sim-base/src/lua_api/state/defaults/area_pois.rs`: map points, with a unit test.
- `crates/sim-base/src/c_api/mount_filters.rs`: source type -1.

## Tests asserting this spec

- `crates/sim-base/src/lua_api/state_defaults/forever_seeds.rs`, `crates/sim-base/src/lua_api/game_data/seeded_auras.rs`: unit tests
- `tests/test_collections.rs`, `tests/forever_visible_ui_15.rs`, `tests/forever_ui64.rs`, `tests/unit_exists_state.rs`, `tests/aura_spell_identifier.rs`
- `tests/c_major_factions_globals.rs`: `forever_starts_with_its_legacy_track_only`
- `tests/c_transmog_heirloom_api.rs`: `forever_starts_with_armor_looks_of_its_own_tables`
- `tests/c_encounter_journal_difficulty.rs`
- `tests/event_scheduler.rs`: `forever_event_scheduler_has_no_events_also_after_a_request`

## Known gaps

- [ ] UNKNOWN: which of the 372 points of the `AreaPOI` table of 1.60.1.70707 the client shows. The simulator shows none.
- [ ] UNKNOWN: which mounts, companions and titles a WoW Forever character can get. A table row does not prove it.
