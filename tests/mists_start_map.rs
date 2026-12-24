//! Mists starts on its own map of Elwynn Forest: `C_Map`, zone text and the original `Blizzard_WorldMap`.
#![cfg(feature = "client-mists")]

use crate::common;
use common::panel_fixtures::{clear_recorded_lua_errors, recorded_lua_errors};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;

#[test]
fn player_starts_in_goldshire_on_the_elwynn_forest_map() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local map = C_Map.GetBestMapForUnit("player")
        assert(map == 37, "player map "..tostring(map))
        local zone = C_Map.GetMapInfo(map)
        assert(zone.name == "Elwynn Forest" and zone.parentMapID == 13 and zone.mapType == 3)
        assert(GetZoneText() == zone.name and GetSubZoneText() == "Goldshire")
        local x, y = C_Map.GetPlayerMapPosition(map, "player"):GetXY()
        assert(x == 0.42 and y == 0.65)
        for _, quest in ipairs({80000, 80001}) do
            assert(GetQuestUiMapID(quest) == map, "map of quest "..quest)
        end
        "#,
    )
    .unwrap();
}

#[test]
fn original_world_map_opens_on_elwynn_forest_with_its_art() {
    let env = WowLuaEnv::new().expect("create Mists Lua environment");
    env.set_screen_size(1024.0, 768.0);
    common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, ScreenKind::Game);
    clear_recorded_lua_errors(&env);
    env.exec("ToggleWorldMap()").unwrap();
    wow_ui_sim::startup::process_pending_timers(&env);
    wow_ui_sim::startup::fire_one_on_update_tick(&env);
    env.exec(
        r#"
        assert(WorldMapFrame:IsShown() and WorldMapFrame:GetMapID() == 37)
        local expected, tiles = {}, 0
        for _, file in ipairs(C_Map.GetMapArtLayerTextures(37, 1)) do expected[file] = true end
        local layer = WorldMapFrame.detailLayerPool:EnumerateActive()()
        for tile in layer.detailTilePool:EnumerateActive() do
            assert(tile:IsShown() and expected[tile:GetTextureFileID()], "tile of another map")
            tiles = tiles + 1
        end
        assert(tiles == 12, "tiles "..tiles)
        WorldMapFrame:NavigateToParentMap()
        assert(WorldMapFrame:GetMapID() == 13, "Eastern Kingdoms above Elwynn Forest")
        "#,
    )
    .unwrap();
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
}
