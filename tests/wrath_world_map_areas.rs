//! The stock Wrath world map draws the explored areas and the floors of the shown map.
#![cfg(feature = "client-wrath")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn started_game() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Lua environment");
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    env
}

/// Selects a zone by its name in `GetMapZones`.
const SHOW_ZONE: &str = r#"
    function ShowZone(continent, name)
        for index, zone in ipairs({GetMapZones(continent)}) do
            if zone == name then return SetMapZoom(continent, index) end
        end
        error('no zone ' .. name)
    end
"#;

#[test]
fn the_map_draws_each_explored_area_of_a_zone() {
    let env = started_game();
    env.exec(SHOW_ZONE).unwrap();
    env.exec(
        r#"
        ShowZone(1, 'Teldrassil')
        assert(GetNumMapOverlays() == 11, GetNumMapOverlays())
        local name, width, height, left, top = GetMapOverlayInfo(1)
        assert(name == 'Interface\\WorldMap\\Teldrassil\\banethilhollow', name)
        assert(width > 0 and height > 0 and left > 0 and top > 0)
        assert(select('#', GetMapOverlayInfo(12)) == 0 and select('#', GetMapOverlayInfo(0)) == 0)
        WorldMapFrame_Update()
        assert(WorldMapOverlay1:IsShown())
        assert(WorldMapOverlay1:GetTexture():lower():find('banethilhollow1', 1, true))
        local _, _, _, x, y = WorldMapOverlay1:GetPoint()
        assert(x == left and y == -top)
        SetMapZoom(0)
        WorldMapFrame_Update()
        assert(GetNumMapOverlays() == 0 and not WorldMapOverlay1:IsShown())
        "#,
    )
    .unwrap();
}

#[test]
fn the_alterac_mountains_are_a_zone() {
    let env = started_game();
    env.exec(SHOW_ZONE).unwrap();
    env.exec(
        r#"
        ShowZone(2, 'Alterac Mountains')
        assert(GetMapInfo() == 'Alterac' and GetCurrentMapAreaID() == 16)
        assert(GetNumMapOverlays() > 0)
        "#,
    )
    .unwrap();
}

#[test]
fn dalaran_has_two_floors() {
    let env = started_game();
    env.exec(SHOW_ZONE).unwrap();
    env.exec(
        r#"
        ShowZone(4, 'Dalaran')
        assert(GetNumDungeonMapLevels() == 2 and GetCurrentMapDungeonLevel() == 1)
        WorldMapFrame_Update()
        WorldMapLevelDropDown_Update()
        assert(WorldMapLevelDropDown:IsShown())
        assert(WorldMapDetailTile1:GetTexture():lower():find('dalaran1_1', 1, true))
        WorldMapLevelDown_OnClick(WorldMapLevelDownButton)
        WorldMapFrame_Update()
        assert(GetCurrentMapDungeonLevel() == 2)
        assert(WorldMapDetailTile1:GetTexture():lower():find('dalaran2_1', 1, true))
        SetDungeonMapLevel(3)
        assert(GetCurrentMapDungeonLevel() == 2)
        ShowZone(4, 'Icecrown')
        assert(GetNumDungeonMapLevels() == 0 and GetCurrentMapDungeonLevel() == 0)
        ShowZone(4, 'Dalaran')
        assert(GetCurrentMapDungeonLevel() == 1)
        "#,
    )
    .unwrap();
}

#[test]
fn the_battleground_tab_counts_down_to_the_next_wintergrasp_battle() {
    let env = started_game();
    env.state().borrow_mut().populate_shipped_scenario();
    env.exec(
        r#"
        local function shown()
            WintergraspTimer_OnUpdate(WintergraspTimer, 0)
            return WintergraspTimer.text:GetText()
        end
        local function expected(time) return PVPBATTLEGROUND_WINTERGRASPTIMER:format(time) end
        assert(GetWintergraspWaitTime() > 5000, GetWintergraspWaitTime())
        assert(shown() ~= expected(WINTERGRASP_IN_PROGRESS))
        A_Admin.SetOutdoorPvPWait(123, 7200)
        local left = GetWintergraspWaitTime()
        assert(left > 7100 and left <= 7200)
        A_Admin.SetOutdoorPvPWait(123)
        assert(GetWintergraspWaitTime() == nil)
        assert(shown() == expected(WINTERGRASP_IN_PROGRESS), shown())
        assert(not pcall(A_Admin.SetOutdoorPvPWait, 1, 60))
        "#,
    )
    .unwrap();
}
