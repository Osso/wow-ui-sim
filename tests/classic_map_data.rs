//! Map data and supplied pins at the original world map of Mists, Era and Anniversary.
#![cfg(classic_client_api)]

use crate::classic_bags_bank::classic_env;
use crate::common::panel_fixtures::recorded_lua_errors;

fn run(lua: &str) {
    let env = classic_env();
    let result = env.exec(lua);
    let errors = recorded_lua_errors(&env);
    assert!(result.is_ok() && errors.is_empty(), "{result:?} {errors:?}");
}

#[test]
fn the_world_map_shows_the_corpse_and_the_place_a_guard_marked() {
    run(r#"
        local map = C_Map.GetBestMapForUnit('player')
        ToggleWorldMap()
        assert(WorldMapFrame:GetMapID() == map)
        assert(not WorldMapFrame:EnumeratePinsByTemplate('CorpsePinTemplate')())
        assert(not WorldMapFrame:EnumeratePinsByTemplate('GossipPinTemplate')())
        ToggleWorldMap()

        A_Admin.SetPlayerHealth(0, 100)
        A_Admin.SetCorpseMapPosition(map, .25, .75)
        A_Admin.SetGossipPoi(map, 7, 'Goldshire Inn', .5, .25, nil, 7)
        ToggleWorldMap()
        local corpse = assert(WorldMapFrame:EnumeratePinsByTemplate('CorpsePinTemplate')(), 'corpse')
        local x, y = corpse:GetPosition()
        assert(corpse:IsShown() and x == .25 and y == .75)
        local inn = assert(WorldMapFrame:EnumeratePinsByTemplate('GossipPinTemplate')(), 'inn')
        x, y = inn:GetPosition()
        assert(inn.name == 'Goldshire Inn' and x == .5 and y == .25)
    "#);
}

/// `Vanilla/UIParent.lua:627` asks another question on a Hardcore realm.
#[cfg(feature = "client-era")]
#[test]
fn a_hardcore_realm_does_not_offer_the_corpse() {
    let env = classic_env();
    let offered = || -> bool {
        env.fire_event("CORPSE_IN_RANGE").unwrap();
        env.eval("local shown = StaticPopup_Visible('RECOVER_CORPSE') ~= nil StaticPopup_Hide('RECOVER_CORPSE') return shown")
            .unwrap()
    };
    env.exec("assert(not C_GameRules.IsHardcoreActive())")
        .unwrap();
    assert!(offered());
    env.exec("A_Admin.SetGameRule('HardcoreRuleset', 1) assert(C_GameRules.IsHardcoreActive())")
        .unwrap();
    assert!(!offered());
}

#[test]
fn supplied_floors_and_graveyards_read_back() {
    run(r#"
        local first = C_Map.GetBestMapForUnit('player')
        local second = C_Map.GetMapInfo(first).parentMapID
        assert(C_Map.GetMapGroupID(first) == nil)
        A_Admin.SetMapGroupMember(first, 5, 2)
        A_Admin.SetMapGroupMember(second, 5, 1)
        assert(C_Map.GetMapGroupID(first) == 5)
        local floors = C_Map.GetMapGroupMembersInfo(5)
        assert(#floors == 2 and floors[1].mapID == second and floors[2].mapID == first)
        assert(floors[2].name == C_Map.GetMapInfo(first).name and floors[2].relativeHeightIndex == 2)

        assert(#C_DeathInfo.GetGraveyardsForMap(first) == 0)
        A_Admin.SetMapGraveyards({ mapID = first, graveyards = { {
            graveyardID = 9, areaPoiID = 3, x = .5, y = .25, name = 'Goldshire',
            textureIndex = 8, isGraveyardSelectable = true,
        } } })
        local graveyard = C_DeathInfo.GetGraveyardsForMap(first)[1]
        assert(graveyard.graveyardID == 9 and graveyard.name == 'Goldshire')
    "#);
}

/// `UiMap.LevelRangeMin` and `LevelRangeMax`: 10 and 20 for The Barrens, none for Kalimdor.
#[cfg(feature = "client-mists")]
#[test]
fn the_area_label_of_kalimdor_shows_the_levels_of_the_barrens() {
    run(r#"
        local kalimdor, barrens = 12, 10
        assert(select('#', C_Map.GetMapLevels(kalimdor)) == 0)
        local x, y
        for step = 0, 2499 do
            local column, row = step % 50 / 50, math.floor(step / 50) / 50
            local zone = C_Map.GetMapInfoAtPosition(kalimdor, column, row)
            if zone and zone.mapID == barrens then x, y = column, row break end
        end
        assert(x, 'a point of The Barrens')
        local label = CreateFrame('Frame', nil, UIParent, 'AreaLabelFrameTemplate')
        local pointer = {
            IsCanvasMouseFocus = function() return true end,
            GetMapID = function() return kalimdor end,
            GetNormalizedCursorPosition = function() return x, y end,
        }
        label.dataProvider = { GetMap = function() return pointer end }
        label:OnUpdate()
        local text = label.Name:GetText()
        assert(text:find('The Barrens', 1, true) == 1 and text:find(' (10-20)', 1, true), text)
    "#);
}

#[test]
fn a_map_without_a_help_text_position_reads_zero() {
    run("assert(C_Map.GetMapArtHelpTextPosition(C_Map.GetBestMapForUnit('player')) == 0)");
}

/// `UiMapGroupMember`: Fargodeep Mine has two floors, and Elwynn Forest has none.
#[cfg(feature = "client-mists")]
#[test]
fn the_floor_menu_of_fargodeep_mine_opens_the_lower_mines() {
    run(r#"
        ToggleWorldMap()
        WorldMapFrame:SetMapID(37)
        local menu = WorldMapFrame.WorldMapLevelDropDown
        assert(not menu:IsShown(), 'Elwynn Forest has no floors')
        WorldMapFrame:SetMapID(38)
        assert(menu:IsShown(), 'floor menu')
        local names, lower = {}, nil
        for _, entry in menu:GetMenuDescription():EnumerateElementDescriptions() do
            names[#names + 1] = entry:GetData().name
            lower = entry
        end
        assert(table.concat(names, ',') == 'Fargodeep Mine,Lower Mines', table.concat(names, ','))
        lower:Pick(MenuInputContext.MouseButton, 'LeftButton')
        assert(WorldMapFrame:GetMapID() == 39, 'the second row opens the lower floor')
    "#);
}
