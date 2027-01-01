//! Rows that only a server or the client tables can give, through the stock Wrath files: units on the
//! world map, score rows, the Raid Browser and the one icon for long buffs.
#![cfg(feature = "client-wrath")]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;

/// Runs in the started game and expects no Lua error of a stock handler.
fn run(lua: &str) {
    let env = WowLuaEnv::new().expect("Lua environment");
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, ScreenKind::Game);
    env.state().borrow_mut().lua_errors.clear();
    env.exec(lua).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(env.state().borrow().lua_errors, Vec::<String>::new());
}

/// `WorldMapFrame.lua:856-975`. The uiMapID of Wintergrasp is 123.
#[test]
fn the_world_map_shows_the_units_of_the_shown_zone() {
    run(r#"
        local function showZone(name)
            for index, zone in ipairs({GetMapZones(4)}) do
                if zone == name then SetMapZoom(4, index) end
            end
            WorldMapButton_OnUpdate(WorldMapButton, 0)
        end
        local function at(frame, x, y)
            local _, _, _, left, top = frame:GetPoint()
            return frame:IsShown()
                and math.abs(left - x * WorldMapDetailFrame:GetWidth()) < 0.01
                and math.abs(top + y * WorldMapDetailFrame:GetHeight()) < 0.01
        end
        A_Admin.SetServerLists([[{
            "team": [{"uiMapID": 123, "x": 0.25, "y": 0.5, "name": "Brann"}],
            "flags": [{"uiMapID": 123, "x": 0.5, "y": 0.25, "texture": "AllianceFlag"}],
            "vehicles": [
                {"uiMapID": 123, "x": 0.75, "y": 0.5, "name": "Siege Engine", "vehicleType": "Drive", "isPossessed": true},
                {"uiMapID": 123, "x": 0.1, "y": 0.1, "name": "Wreck", "vehicleType": "Drive", "isAlive": false}
            ]
        }]])
        ShowUIPanel(WorldMapFrame)
        showZone("Wintergrasp")
        assert(at(WorldMapRaid1, 0.25, 0.5) and WorldMapRaid1.name == "Brann")
        assert(not WorldMapRaid2:IsShown())
        assert(at(WorldMapFlag1, 0.5, 0.25) and not WorldMapFlag2:IsShown())
        assert(WorldMapFlag1Texture:GetTexture():lower():find("allianceflag", 1, true))
        assert(at(MAP_VEHICLES[1], 0.75, 0.5) and MAP_VEHICLES[1].name == "Siege Engine")
        assert(not MAP_VEHICLES[2]:IsShown(), "a destroyed vehicle")
        showZone("Icecrown")
        assert(GetNumBattlefieldPositions() == 0 and not WorldMapRaid1:IsShown())
        assert(not WorldMapFlag1:IsShown() and not MAP_VEHICLES[1]:IsShown())
    "#);
}

#[test]
fn the_world_map_marks_where_the_spirit_appears() {
    run(r#"
        ShowUIPanel(WorldMapFrame)
        for index, zone in ipairs({GetMapZones(4)}) do
            if zone == "Wintergrasp" then SetMapZoom(4, index) end
        end
        A_Admin.SetDeathReleasePosition(123, 0.5, 0.25)
        WorldMapButton_OnUpdate(WorldMapButton, 0)
        assert(not WorldMapDeathRelease:IsShown(), "the player is alive")
        A_Admin.SetPlayerHealth(0, 100)
        WorldMapButton_OnUpdate(WorldMapButton, 0)
        assert(WorldMapDeathRelease:IsShown())
        local _, _, _, x = WorldMapDeathRelease:GetPoint()
        assert(math.abs(x - WorldMapDetailFrame:GetWidth() / 2) < 0.01)
    "#);
}

/// `WorldStateFrame.lua:113-175`.
#[test]
fn score_rows_and_a_capture_bar_show_at_the_top() {
    run(r#"
        A_Admin.SetServerLists([[{"worldStates": [
            {"text": "2/3", "icon": "Interface\\TargetingFrame\\UI-PVP-Alliance", "tooltip": "Alliance flags",
             "state": 2, "dynamicIcon": "Interface\\WorldStateFrame\\HordeFlag", "dynamicTooltip": "Horde flag taken"},
            {"text": "hidden", "state": 0},
            {"extendedUi": "CAPTUREPOINT", "extendedUiStates": [1, 75, 20]}
        ]}]])
        assert(AlwaysUpFrame1:IsShown() and AlwaysUpFrame1Text:GetText() == "2/3")
        assert(AlwaysUpFrame1DynamicIconButton:IsShown())
        assert(AlwaysUpFrame1DynamicIconButton.tooltip == "Horde flag taken")
        assert(not AlwaysUpFrame2 or not AlwaysUpFrame2:IsShown())
        assert(WorldStateCaptureBar1:IsShown())
        A_Admin.SetServerLists("{}")
        assert(not AlwaysUpFrame1:IsShown() and not WorldStateCaptureBar1:IsShown())
    "#);
}

const LISTINGS: &str = r#"
    A_Admin.SetRaidBrowserListings([=[[
        {"raids": [279], "name": "Muradin", "level": 80, "className": "Warrior", "class": "WARRIOR", "tank": true},
        {"raids": [279], "name": "Aethas", "level": 79, "className": "Mage", "class": "MAGE", "damage": true,
         "comment": "need healers",
         "members": [{"name": "Rhonin", "level": 80, "relationship": "friend"}, {"name": "Krasus", "level": 80}],
         "encounters": [{"name": "Lord Marrowgar", "killed": true}, {"name": "Lady Deathwhisper"}]},
        {"raids": [1], "name": "Elsewhere", "level": 80}
    ]]=])
    ShowUIPanel(LFRParentFrame)
    LFRFrame_SetActiveTab(2)
    LFRBrowseFrameRaidDropDownButton_OnClick({value = 279})
    function names()
        local list = {}
        for index = 1, NUM_LFR_LIST_BUTTONS do
            local button = _G["LFRBrowseFrameListButton" .. index]
            if button:IsShown() then table.insert(list, button.name:GetText()) end
        end
        return table.concat(list, " ")
    end
"#;

/// `LFRFrame.lua:485-690`.
#[test]
fn the_raid_browser_lists_and_sorts_the_players_of_a_raid() {
    run(&format!(
        "{LISTINGS}{}",
        r#"
        assert(names() == "Muradin Aethas", names())
        assert(LFRBrowseFrameListButton1.tankIcon:IsShown())
        assert(LFRBrowseFrameListButton2.partyIcon:IsShown())
        LFRBrowseButton_OnEnter(LFRBrowseFrameListButton2)
        local lines = {}
        for index = 1, GameTooltip:NumLines() do
            table.insert(lines, (_G["GameTooltipTextLeft" .. index]:GetText() or ""))
        end
        local text = table.concat(lines, "|")
        assert(text:find("Rhonin", 1, true) and not text:find("Krasus", 1, true), text)
        assert(text:find("need healers", 1, true) and text:find("Lord Marrowgar", 1, true), text)
        SearchLFGSort("name")
        assert(names() == "Aethas Muradin", names())
        SearchLFGSort("name")
        assert(names() == "Muradin Aethas", names())
        LFRBrowseFrameRaidDropDownButton_OnClick({value = "none"})
        assert(names() == "" and SearchLFGGetJoinedID() == nil)
        "#
    ));
}

#[test]
fn the_player_is_listed_for_a_raid_and_has_no_queue() {
    run(&format!(
        "{LISTINGS}{}",
        r#"
        ClearAllLFGDungeons()
        SetLFGDungeon(279)
        SetLFGComment("frost")
        JoinLFG()
        RefreshLFGList()
        assert(GetLFGMode() == "listed", tostring(GetLFGMode()))
        assert(IsListedInLFR() and not select(3, GetLFGInfoServer()))
        assert(names():find(UnitName("player"), 1, true), names())
        local own = LFRBrowseFrameListButton1
        assert(own.unitName == UnitName("player") and not own:IsEnabled() or own:IsEnabled() == 0)
        assert(select(5, SearchLFGGetResults(1)) == "frost")
        LeaveLFG()
        RefreshLFGList()
        assert(GetLFGMode() == nil and not IsListedInLFR())
        assert(names() == "Muradin Aethas", names())
        "#
    ));
}

/// `BuffFrame.lua:220`: Fortitude goes to the one icon, Renew does not.
#[test]
fn long_buffs_move_to_the_consolidated_icon() {
    run(r#"
        CONSOLIDATE_BUFFS = "1"
        A_Admin.ClearBuffs()
        A_Admin.AddBuff(48161, "Power Word: Fortitude", 135987, 3600, 0)
        A_Admin.AddBuff(139, "Renew", 135953, 15, 0)
        BuffFrame_Update()
        assert(ConsolidatedBuffs:IsShown() and ConsolidatedBuffsCount:GetText() == "1")
        local consolidated = {}
        for index = 1, 2 do
            consolidated[UnitAura("player", index, "HELPFUL")] = _G["BuffButton" .. index].consolidated or false
        end
        assert(consolidated["Power Word: Fortitude"] == true and consolidated["Renew"] == false)
    "#);
}
