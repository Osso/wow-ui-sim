#![cfg(feature = "gui")]

//! Tests for MapCanvas pin infrastructure and world quest pin display.

use crate::common;
mod render_order_support;

#[cfg(not(feature = "client-wrath"))]
use render_order_support::env_with_isolated_world_map;
use wow_ui_sim::lua_api::WowLuaEnv;

const FOG_PIN_MAP_REFRESH_LUA: &str = r#"
local pin = WorldMapFrame:EnumeratePinsByTemplate("FogOfWarPinTemplate")()
if not pin then return "missing_fog_pin" end

WorldMapFrame:SetMapID(981)
local firstMap, firstFog = pin:GetUiMapID(), pin.fogOfWarID
if firstMap ~= 981 or firstFog ~= 4 or not pin:IsShown() then return "first_map" end

WorldMapFrame:SetMapID(1032)
local secondMap, secondFog = pin:GetUiMapID(), pin.fogOfWarID
if secondMap ~= 1032 or secondFog ~= 5 or not pin:IsShown() then return "second_map" end

WorldMapFrame:SetMapID(2248)
if pin:IsShown() or pin.fogOfWarID ~= nil then return "stale_fog_pin_state" end
return "ok"
"#;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

#[test]
fn test_default_map_is_isle_of_dorn() {
    let env = env();
    let map_id: i32 = env
        .eval(r#"return C_Map.GetBestMapForUnit('player')"#)
        .unwrap();
    assert_eq!(map_id, crate::quest_scenario::HOME_MAP);
}

#[test]
fn test_isle_of_dorn_has_seeded_world_quests() {
    let env = env();
    crate::quest_scenario::supply_where_no_world_quests_ship(&env);
    let map_id = crate::quest_scenario::HOME_MAP;
    let count: i32 = env
        .eval(&format!("return #C_TaskQuest.GetQuestsOnMap({map_id})"))
        .unwrap();
    assert_eq!(count, 2, "current fixture has exactly two map tasks");
}

#[test]
fn test_default_map_has_world_quests() {
    let env = env();
    if !wow_ui_sim::client_profile::ACTIVE.ships_world_quests() {
        let empty: i32 = env
            .eval("return #C_TaskQuest.GetQuestsOnMap(C_Map.GetBestMapForUnit('player'))")
            .unwrap();
        assert_eq!(empty, 0, "a client without world quests has no world tasks");
        crate::quest_scenario::supply(&env);
    }
    let count: i32 = env
        .eval(
            r#"
            local mapID = C_Map.GetBestMapForUnit('player')
            return #C_TaskQuest.GetQuestsOnMap(mapID)
        "#,
        )
        .unwrap();
    assert!(
        count > 0,
        "Default map should have seeded world quests for pin display"
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn world_map_fog_pin_refreshes_for_two_maps_and_hides_stale_assets() {
    let env = env_with_isolated_world_map();
    let previous_errors = env.state().borrow().lua_errors.len();
    let result: String = env.eval(FOG_PIN_MAP_REFRESH_LUA).unwrap();
    let current_errors = env.state().borrow().lua_errors.len();
    assert_eq!(result, "ok", "fog pin refresh failed: {result}");
    assert_eq!(
        current_errors, previous_errors,
        "map changes produced Lua errors"
    );
}

// The Wrath cache has no Blizzard_MapCanvas; its WorldMapFrame.lua has no pin pools.
// The Era and Anniversary world maps add no quest provider
// (`Blizzard_WorldMap/Vanilla/Blizzard_WorldMap.lua:182`, `TBC/Blizzard_WorldMap.lua:184`).
#[cfg(not(any(feature = "client-wrath", vanilla_client_api)))]
#[test]
fn world_map_zone_map_shows_seeded_quest_pins() {
    let env = env_with_isolated_world_map();
    #[cfg(not(feature = "client-wowforever"))]
    env.exec(&format!(
        "TEST_QUEST_MAP={}",
        crate::quest_scenario::HOME_MAP
    ))
    .unwrap();

    let (pin_count, debug): (i32, String) = env
        .eval(
            r#"
            if not (WorldMapFrame and WorldMapFrame:IsShown()) then
                return -1, "WorldMapFrame not shown"
            end

            WorldMapFrame:SetMapID(TEST_QUEST_MAP)

            local count = 0
            for _pin in WorldMapFrame:EnumeratePinsByTemplate("QuestPinTemplate") do
                count = count + 1
            end

            local quests = C_QuestLog.GetQuestsOnMap(TEST_QUEST_MAP)
            local mapID = WorldMapFrame:GetMapID() or 0
            return count, string.format(
                "map=%s quests=%s",
                tostring(mapID),
                tostring(quests and #quests or -1)
            )
            "#,
        )
        .expect("world map quest pin query should run");

    assert!(
        pin_count > 0,
        "seeded zone map should show quest pins: {debug}"
    );
}
