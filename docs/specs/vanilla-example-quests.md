# Example quests and party of the Era, Anniversary and Mists clients

The shipped example data of these clients shows no content of a later expansion.

## What it must do

- [ ] The quest log has the zone header "Elwynn Forest" and the two authored quests 80000 and 80001. The header is INFERRED from the quest texts, which name Stormwind, Goldshire and Ironforge.
- [ ] Era and Anniversary: the areas of the authored quests are on map 1429, where the player starts. Mists: map 37.
- [ ] No world quest is in the quest log or on a map (INFERRED for Mists: world quests came with a later expansion). A test or a host can supply rows with `supply_quest_scenario`.
- [ ] Quests have level 80 or the level cap of the client, if that is lower. A new party member has the level of the player.

## Implementation inventory

- `src/lua_api/globals/quest_surface/data.rs`, `crates/sim-base/src/lua_api/sim_substates/quest_log.rs`, `crates/sim-base/src/quest_poi_blobs.rs`, `src/c_api/c_quest_log.rs` (`QUEST_LOG_HEADER_TITLE`).
- `src/lua_api/game_data.rs`, `src/lua_api/globals/group_verbs.rs`, `src/lua_api/globals/admin_party_target_helpers.rs` for the party.
- `ClientProfile::ships_world_quests` and `starts_in_elwynn_forest` in `src/client_profile.rs`.

## Known gaps

- [ ] Era and Anniversary start on map 1429 and Mists on map 37 (Elwynn Forest), see [map art data](map-art-data.md).
- [ ] Wrath keeps the example world quests and the start map 2248.
- [ ] The outlines of the quest areas are the authored Retail shapes. On Era and Anniversary they do not follow the terrain of Elwynn Forest.

## Tests

`tests/c_quest_log_probes.rs`, `tests/map_canvas_pins.rs`, `tests/world_quest_api.rs`, `tests/quest_turn_in_model.rs`, `tests/admin_party_api.rs`.
