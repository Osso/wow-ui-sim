# Event payloads and delivery

Small contracts for events that the simulator sends from its own inputs.

## What it must do

### ACHIEVEMENT_EARNED

- [ ] Send `achievementID, alreadyEarned`, except on Wrath. VERIFIED: `AchievementInfoDocumentation.lua` declares both on the six documented clients.
- [ ] A first earn sends `false`. The Forever input `A_Admin.SetAchievementEarned(id, true)` sends `true` for an achievement that is already earned. INFERRED: the values; Retail names the argument `alreadyEarnedOnAccount` in its alert code.
- The second argument can be nil: three other native paths of Retail, Forever, PTR and Mists do not supply it (VERIFIED). The simulator models only the live earn, whose value is never nil. VERIFIED for a live earn: `true` only if the client already holds the achievement of this player with a different date. INFERRED: `false` for the first earn. UNKNOWN: the second argument on Wrath.
- [ ] Wrath sends only the ID. VERIFIED: `FrameXML/AlertFrames.lua:9-16` reads only the ID.

### Group finder, trading post and quest events

- [ ] Use the common event dispatch: event callbacks, unit callbacks, and the precall, normal and postcall `OnEvent` scripts of each listener. The old private loops called only the normal script.
- [ ] A handler error goes to the error handler, and the next listener still receives the event.

### Realm name in payloads and queries

- [ ] A player without a supplied realm has the realm `SimRealm` in `GetRealmName`, `GetNormalizedRealmName`, `SelectedRealmName`, `UnitFullName`, `GetPlayerInfoByGUID`, `UnitNameFromGUID`, the addon message sender and the SavedVariables folder. This is a simulator value.
- [ ] On Forever, `UnitFullName("player")` returns an empty second value without a surname or a supplied realm.
- [ ] An XML handler that did not compile gives `attempt to call a nil value` at each dispatch, also at the `ADDON_LOADED` of an add-on that loads on demand. INFERRED: wowless client suite.

## Implementation inventory

- `crates/sim-housing/src/lua_api/globals/admin_collections.rs`: achievement inputs and their event.
- `src/lua_api/globals/lfg_list.rs::fire_event_with_args`: group finder, trading post and matchmaker events.
- `crates/sim-base/src/lua_api/state_types/character_world.rs`: `DEFAULT_REALM_NAME`, `PlayerState::realm_or_default`.
- `src/lua_api/globals/quest_surface/`: `QUEST_DATA_LOAD_RESULT`, `QUEST_DETAIL`, `QUEST_PROGRESS`, `QUEST_COMPLETE`.

## Tests asserting this spec

- `tests/achievements_api.rs`: `test_earn_achievement_sets_earned_and_fires_event`, `test_earn_achievement_does_not_fire_duplicate_event`, `repeated_achievement_input_reports_already_earned` (Forever).
- `tests/quest_async.rs`: `quest_load_result_reports_a_listener_error`, `quest_load_result_goes_to_frames_and_not_to_event_callbacks` (Retail, PTR, Forever).
- `tests/test_premade_groups.rs`: `application_status_goes_to_frames_and_not_to_event_callbacks` (Retail, PTR, Forever).
- `src/lua_api/globals/real/player_identity.rs::supplied_player_realm_reaches_name_and_guid_queries`.
