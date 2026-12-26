#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use crate::blizzard_minimap_hybrid_state::load_hybrid_minimap_addon;
use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;
use wow_ui_sim::lua_api::WowLuaEnv;

// UiMapAssignment: Durotar and Elwynn Forest in each pinned build.
#[cfg(feature = "client-retail")]
const MAPS: [(i32, f64, f64); 2] = [(1, 5287.5, 3525.0), (37, 3470.84008, 2314.62012)];
#[cfg(feature = "client-wowforever")]
const MAPS: [(i32, f64, f64); 2] = [
    (1411, 5287.49963, 3524.99988),
    (1429, 3470.83325, 2314.58301),
];

fn with_hybrid(run: impl FnOnce(&WowLuaEnv)) {
    with_blizzard_addon_startup_shape(&["Blizzard_Minimap"], &[], |env, loaded| {
        assert!(loaded.iter().any(|name| name == "Blizzard_Minimap"));
        load_hybrid_minimap_addon(env);
        env.exec("assert(C_AddOns.IsAddOnLoaded('Blizzard_HybridMinimap'))")
            .unwrap();
        run(env);
    });
}

#[test]
fn hybrid_minimap_restores_ground_textures_when_hidden() {
    with_hybrid(|env| env.exec(HYBRID_GROUND).unwrap());
}

const HYBRID_GROUND: &str = r#"
    HybridMinimap:Hide()
    HybridMinimap:Show()
    assert(not C_Minimap.GetDrawGroundTextures(), 'shown hybrid minimap suppresses native ground')
    HybridMinimap:Hide()
    assert(C_Minimap.GetDrawGroundTextures(), 'hidden hybrid minimap restores native ground')
    A_Admin.SetActivityReadings('{"drawMinimapGroundTextures":true,"forceMinimapGroundTextures":true}')
    HybridMinimap:Show()
    assert(C_Minimap.GetDrawGroundTextures(), 'forced ground drawing survives the hybrid redraw request')
"#;

#[test]
fn hybrid_minimap_restores_rotation_policy_when_hidden() {
    with_hybrid(|env| env.exec(HYBRID_ROTATION).unwrap());
}

const HYBRID_ROTATION: &str = r#"
    local rotatePreference = GetCVar('rotateMinimap')
    HybridMinimap:Hide()
    HybridMinimap:Show()
    assert(C_Minimap.IsRotateMinimapIgnored(), 'shown hybrid minimap ignores rotation')
    HybridMinimap:Hide()
    assert(not C_Minimap.IsRotateMinimapIgnored(), 'hidden hybrid minimap restores rotation policy')
    assert(GetCVar('rotateMinimap') == rotatePreference, 'rotation override does not replace the preference')
"#;

const HYBRID_SIZE: &str = r#"
    local width, height = C_Map.GetMapWorldSize(%MAP%)
    assert(math.abs(width - %WIDTH%) < 0.003 and math.abs(height - %HEIGHT%) < 0.003,
        'map dimensions must be world yards, not art pixels')
    assert(HybridMinimap:IsShown() and HybridMinimap:GetMapID() == %MAP%, 'original hybrid map selected the supplied map')
    local actual = HybridMinimap.MapCanvas:GetWidth()
    local expected = Minimap:GetWidth() * %WIDTH% / 500
    assert(math.abs(actual - expected) < 0.01, 'hybrid canvas width follows world extent')
"#;

#[test]
fn hybrid_minimap_scales_two_maps_in_world_yards() {
    with_hybrid(|env| {
        env.exec("A_Admin.SetMinimapViewRadius(250); A_Admin.SetShouldUseHybridMinimap(true)")
            .unwrap();
        for (map, width, height) in MAPS {
            env.exec(&format!("A_Admin.SetPlayerMap({map})")).unwrap();
            env.fire_event("PLAYER_ENTERING_WORLD").unwrap();
            let script = HYBRID_SIZE
                .replace("%MAP%", &map.to_string())
                .replace("%WIDTH%", &width.to_string())
                .replace("%HEIGHT%", &height.to_string());
            env.exec(&script).unwrap();
        }
    });
}

fn with_world_map(run: impl FnOnce(&WowLuaEnv)) {
    with_blizzard_addon_startup_shape(
        &[
            "Blizzard_WorldMap",
            "Blizzard_FrameXML",
            "Blizzard_UIParentPanelManager",
        ],
        &[],
        |env, loaded| {
            assert!(loaded.iter().any(|name| name == "Blizzard_WorldMap"));
            run(env);
        },
    );
}

fn check_maps(env: &WowLuaEnv, script: &str) {
    let script = script
        .replace("%FIRST%", &MAPS[0].0.to_string())
        .replace("%SECOND%", &MAPS[1].0.to_string());
    env.exec(&script).unwrap();
}

const GOSSIP_POI: &str = r#"
    A_Admin.SetGossipPoi(%FIRST%, 401, 'First gossip', 0.2, 0.8, nil, 3)
    A_Admin.SetGossipPoi(%SECOND%, 402, 'Second gossip', 0.7, 0.3, nil, 14)
    for _, row in ipairs({{%FIRST%,55,72,1,18},{%SECOND%,1,18,19,36}}) do
        OpenWorldMap(row[1])
        local pin = assert(WorldMapFrame:EnumeratePinsByTemplate('GossipPinTemplate')())
        local left, top, _, bottom, right = pin.Texture:GetTexCoord()
        assert(left * 256 == row[2] and right * 256 == row[3], 'gossip pin must crop columns')
        assert(top * 512 == row[4] and bottom * 512 == row[5], 'gossip pin must crop rows')
    end
"#;

#[test]
fn world_map_gossip_pins_crop_two_sprite_indices() {
    with_world_map(|env| check_maps(env, GOSSIP_POI));
}

#[cfg(feature = "client-retail")]
const CROSS_FACTION: &str = r#"
    A_Admin.SetLfgQueueData({
        {categoryID=LE_LFG_CATEGORY_LFD, entryID=2693, hideName=false, premadeLaunchCount=3},
    }, {})
    A_Admin.SetPartySize(1)
    assert(LFG_TryGetCrossFactionQueueFailureMessage({906}) == ERR_LFG_NO_CROSS_FACTION_PARTIES)
    assert(LFG_TryGetCrossFactionQueueFailureMessage({744}) == nil)
    assert(LFG_TryGetCrossFactionQueueFailureMessage({2693}) == CROSS_FACTION_RAID_DUNGEON_FINDER_NOT_ENOUGH_MEMBERS_ERROR)
    assert(LFG_TryGetCrossFactionQueueFailureMessage({906,2693}) == ERR_LFG_NO_CROSS_FACTION_PARTIES_MULTIPLE)
    A_Admin.SetPartySize(2)
    assert(LFG_TryGetCrossFactionQueueFailureMessage({2693}) == nil)
"#;

#[cfg(feature = "client-retail")]
#[test]
fn group_finder_distinguishes_queue_policy_and_live_premade_size() {
    with_blizzard_addon_startup_shape(&["Blizzard_GroupFinder"], &[], |env, loaded| {
        assert!(loaded.iter().any(|name| name == "Blizzard_GroupFinder"));
        env.exec(CROSS_FACTION).unwrap();
    });
}

const RAID_FINDER: &str = r#"
    local panel = %PANEL%
    assert(type(SlashCmdList.RAIDFINDER) == 'function', 'original Raid Finder command is registered')
    HideUIPanel(panel)
    A_Admin.SetLfrAvailability(false)
    SlashCmdList.RAIDFINDER('')
    assert(not panel:IsShown(), 'disabled Raid Finder leaves the panel closed')
    A_Admin.SetLfrAvailability(true)
    SlashCmdList.RAIDFINDER('')
    assert(panel:IsShown(), 'enabled Raid Finder opens the selected panel')
"#;

#[test]
fn raid_finder_slash_command_obeys_service_availability() {
    let (panel, roots): (&str, &[_]) = if cfg!(feature = "client-wowforever") {
        (
            "LFGParentFrame",
            &[
                "Blizzard_ChatFrameBase",
                "Blizzard_Game",
                "Blizzard_GroupFinder_VanillaStyle",
            ],
        )
    } else {
        (
            "PVEFrame",
            &["Blizzard_ChatFrameBase", "Blizzard_GroupFinder"],
        )
    };
    with_blizzard_addon_startup_shape(roots, &[], |env, loaded| {
        assert!(loaded.iter().any(|name| name == "Blizzard_ChatFrameBase"));
        env.exec(&RAID_FINDER.replace("%PANEL%", panel)).unwrap();
    });
}

#[cfg(feature = "client-retail")]
const SCENARIO_FINDER: &str = r#"
    A_Admin.SetTimerunningSeasonID(Constants.TimerunningConsts.TIMERUNNING_SEASON_PANDARIA)
    A_Admin.SetScenarioFinderAvailability(false, 'Scenario service unavailable')
    PVEFrame_ShowFrame('GroupFinderFrame', 'LFDParentFrame')
    GroupFinderFrame_EvaluateButtonVisibility(GroupFinderFrame)
    local scenario = GroupFinderFrame.groupButton2
    assert(not scenario:IsEnabled() and scenario.tooltip == 'Scenario service unavailable')
    A_Admin.SetScenarioFinderAvailability(true, '')
    GroupFinderFrame_EvaluateButtonVisibility(GroupFinderFrame)
    assert(scenario:IsEnabled() and scenario.tooltip == nil)
"#;

#[cfg(feature = "client-retail")]
#[test]
fn timerunning_group_finder_tab_obeys_supplied_scenario_eligibility() {
    with_blizzard_addon_startup_shape(&["Blizzard_GroupFinder"], &[], |env, loaded| {
        assert!(loaded.iter().any(|name| name == "Blizzard_GroupFinder"));
        env.exec(SCENARIO_FINDER).unwrap();
    });
}

const SHIELD: &str = r#"
    local function hasBlockRow(item)
        A_Admin.EquipItem(17, item)
        A_Admin.SetPlayerBlockChance(12.5)
        PaperDollFrame_UpdateStats()
        %CHECK_ROWS%
        return false
    end
    ToggleCharacter('PaperDollFrame')
    assert(hasBlockRow(%SHIELD%), 'shield should show the block row')
    assert(not hasBlockRow(%WEAPON%), 'a weapon in the offhand should hide the block row')
"#;

#[cfg(feature = "client-retail")]
const BLOCK_ROWS: &str = r#"
    for row in CharacterStatsPane.statsFramePool:EnumerateActive() do
        if row.Label:GetText() == STAT_FORMAT:format(STAT_BLOCK) then return true end
    end
"#;

#[cfg(feature = "client-wowforever")]
const BLOCK_ROWS: &str = r#"
    local pane = CharacterFrame:GetStatsPane()
    assert(pane:IsVisible())
    for _, row in ipairs(pane.elementData) do
        if not row.isHeader and row.name == 'BLOCK' then return true end
    end
"#;

fn check_paper_doll_shield(env: &WowLuaEnv, shield: i32, weapon: i32) {
    let checks = SHIELD
        .replace("%CHECK_ROWS%", BLOCK_ROWS)
        .replace("%SHIELD%", &shield.to_string())
        .replace("%WEAPON%", &weapon.to_string());
    env.exec(&checks).unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn paper_doll_displays_block_for_shield_but_not_weapon() {
    #[cfg(feature = "client-retail")]
    with_blizzard_addon_startup_shape(&["Blizzard_UIPanels_Game"], &[], |env, loaded| {
        assert!(loaded.iter().any(|name| name == "Blizzard_UIPanels_Game"));
        check_paper_doll_shield(env, 249921, 193756);
    });
    #[cfg(feature = "client-wowforever")]
    check_paper_doll_shield(&crate::common::forever_game_env(), 2217, 2848);
}

#[test]
fn original_splash_gate_respects_new_character_boost() {
    with_blizzard_addon_startup_shape(&["Blizzard_SharedXML"], &[], |env, loaded| {
        assert!(loaded.iter().any(|name| name == "Blizzard_SharedXML"));
        env.exec(
            r#"
            A_Admin.SetSplashScreenObservation('{"canView":true}')
            assert(C_GameRules.IsStandard())
            A_Admin.SetGlobalObservations('{"characterNewlyBoosted":true}')
            assert(not GameRulesUtil.ShouldShowSplashScreen(), 'boost suppresses splash screen')
            A_Admin.SetGlobalObservations('{"characterNewlyBoosted":false}')
            assert(GameRulesUtil.ShouldShowSplashScreen(), 'ordinary character sees splash screen')
        "#,
        )
        .unwrap();
    });
}

#[cfg(feature = "client-retail")]
#[test]
fn original_group_finder_refresh_retains_only_eligible_backfill_offer() {
    with_blizzard_addon_startup_shape(&["Blizzard_GroupFinder"], &[], |env, loaded| {
        assert!(loaded.iter().any(|name| name == "Blizzard_GroupFinder"));
        env.exec(BACKFILL).unwrap();
    });
}

#[cfg(feature = "client-retail")]
const BACKFILL: &str = r#"
    local handler = LFGEventFrame:GetScript('OnEvent')
    A_Admin.SetInCombat(true)
    handler(LFGEventFrame, 'LFG_OFFER_CONTINUE', 'The Stonevault', 1203, 1)
    assert(LFGEventFrame.queuedContinueName == 'The Stonevault')
    A_Admin.SetGlobalObservations('{"partyLfgBackfillAllowed":true}')
    handler(LFGEventFrame, 'GROUP_ROSTER_UPDATE')
    assert(LFGEventFrame.queuedContinueName == 'The Stonevault', 'eligible offer retained')
    A_Admin.SetGlobalObservations('{"partyLfgBackfillAllowed":false}')
    handler(LFGEventFrame, 'GROUP_ROSTER_UPDATE')
    assert(LFGEventFrame.queuedContinueName == nil, 'ineligible offer discarded')
"#;
