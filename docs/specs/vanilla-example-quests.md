# Example quests and party of the Era and Anniversary clients

The shipped example data of a client with the original game world shows no content of a later expansion.

## What it must do

- [ ] The quest log has the zone header "Elwynn Forest" and the two authored quests 80000 and 80001. The header is INFERRED from the quest texts, which name Stormwind, Goldshire and Ironforge.
- [ ] Era: the areas of the authored quests are on map 1429, where the player starts.
- [ ] No world quest is in the quest log or on a map. A test or a host can supply rows with `supply_quest_scenario`.
- [ ] Quests and default party members have level 80 or the level cap of the client, if that is lower.

## Implementation inventory

- `src/lua_api/globals/quest_surface/data.rs`, `src/lua_api/sim_substates/quest_log.rs`, `src/quest_poi_blobs.rs`, `src/c_api/c_quest_log.rs` (`QUEST_LOG_HEADER_TITLE`).
- `src/lua_api/game_data.rs`, `src/lua_api/globals/group_verbs.rs`, `src/lua_api/globals/admin_party_target_helpers.rs` for the party.
- `ClientProfile::has_vanilla_world` in `src/client_profile.rs`.

## Known gaps

- [ ] Era starts on its own map 1429 (Elwynn Forest), see [map art data](map-art-data.md). Anniversary still starts on 2248 (Isle of Dorn) with the shared map table; its `UiMap` export is not pinned.
- [ ] The outlines of the quest areas are the authored Retail shapes. On Era they do not follow the terrain of Elwynn Forest.

## Tests

`tests/c_quest_log_probes.rs`, `tests/map_canvas_pins.rs`, `tests/world_quest_api.rs`, `tests/quest_turn_in_model.rs`, `tests/admin_party_api.rs`.
