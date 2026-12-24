//! The Era world map: the client's own `UiMap` rows, art, overlays and rectangles,
//! through `C_Map` and the original `Blizzard_WorldMap`.
#![cfg(feature = "client-era")]

use crate::common;
use common::panel_fixtures::{clear_recorded_lua_errors, recorded_lua_errors};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;

fn era_game_screen() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create Era Lua environment");
    env.set_screen_size(1024.0, 768.0);
    common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, ScreenKind::Game);
    clear_recorded_lua_errors(&env);
    env
}

#[test]
fn player_starts_in_goldshire_on_the_elwynn_forest_map() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local map = C_Map.GetBestMapForUnit("player")
        assert(map == 1429, "player map "..tostring(map))
        local zone = C_Map.GetMapInfo(map)
        assert(zone.name == "Elwynn Forest" and zone.parentMapID == 1415)
        assert(GetZoneText() == zone.name and GetSubZoneText() == "Goldshire")
        local x, y = C_Map.GetPlayerMapPosition(map, "player"):GetXY()
        assert(math.abs(x - 0.42) < 1e-9 and math.abs(y - 0.65) < 1e-9)
        -- The same world position on the continent is inside the zone's rectangle.
        local cx, cy = C_Map.GetPlayerMapPosition(1415, "player"):GetXY()
        local left, right, top, bottom = C_Map.GetMapRectOnMap(map, 1415)
        assert(left < cx and cx < right and top < cy and cy < bottom)
        assert(C_Map.GetPlayerMapPosition(1414, "player") == nil, "not on Kalimdor")
        "#,
    )
    .unwrap();
}

#[test]
fn child_maps_are_found_at_their_world_regions() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local function center(map, parent)
            local left, right, top, bottom = C_Map.GetMapRectOnMap(map, parent)
            assert(left and left < right and top < bottom, "no rectangle for "..map)
            assert(left >= 0 and right <= 1 and top >= 0 and bottom <= 1, "outside "..parent)
            return (left + right) / 2, (top + bottom) / 2
        end
        local function mapAt(parent, x, y)
            local info = C_Map.GetMapInfoAtPosition(parent, x, y)
            return info and info.mapID
        end
        -- Elwynn Forest, Westfall, Dun Morogh, and Stormwind City inside Elwynn Forest.
        for _, map in ipairs({1429, 1436, 1426, 1453}) do
            assert(mapAt(1415, center(map, 1415)) == map, "map at the center of "..map)
        end
        for _, continent in ipairs({1414, 1415}) do
            assert(mapAt(947, center(continent, 947)) == continent)
        end
        assert(mapAt(1415, 0.01, 0.01) == nil, "open sea")
        -- Battlegrounds have no region on the Azeroth map.
        assert(select("#", C_Map.GetMapRectOnMap(1460, 947)) == 0)
        "#,
    )
    .unwrap();
}

#[test]
fn original_world_map_shows_elwynn_forest_with_its_art_and_overlays() {
    let env = era_game_screen();
    env.exec("ToggleWorldMap()").unwrap();
    wow_ui_sim::startup::process_pending_timers(&env);
    wow_ui_sim::startup::fire_one_on_update_tick(&env);
    env.exec(
        r#"
        assert(WorldMapFrame:IsShown() and WorldMapFrame:GetMapID() == 1429)
        local canvas = WorldMapFrame:GetCanvas()
        assert(canvas:GetWidth() == 1002 and canvas:GetHeight() == 668)

        local expected, tiles = {}, 0
        for _, file in ipairs(C_Map.GetMapArtLayerTextures(1429, 1)) do expected[file] = true end
        assert(expected[271579], "first Elwynn Forest tile")
        local layer = WorldMapFrame.detailLayerPool:EnumerateActive()()
        for tile in layer.detailTilePool:EnumerateActive() do
            assert(tile:IsShown() and expected[tile:GetTextureFileID()], "tile of another map")
            tiles = tiles + 1
        end
        assert(tiles == 12, "tiles "..tiles)

        assert(#C_MapExplorationInfo.GetExploredMapTextures(1429) > 0)
        local pin = WorldMapFrame:EnumeratePinsByTemplate("MapExplorationPinTemplate")()
        assert(pin.overlayTexturePool:EnumerateActive()(), "no explored area is drawn")

        WorldMapFrame:SetMapID(1415)
        assert(WorldMapFrame:GetMapID() == 1415)
        WorldMapFrame:NavigateToParentMap()
        assert(WorldMapFrame:GetMapID() == 947, "Azeroth above Eastern Kingdoms")
        "#,
    )
    .unwrap();
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
}
