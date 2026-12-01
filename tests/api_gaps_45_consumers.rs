#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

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
    with_blizzard_addon_startup_shape(
        &[
            "Blizzard_Minimap",
            "Blizzard_SharedMapDataProviders",
            "Blizzard_HybridMinimap",
        ],
        &[],
        |env, loaded| {
            assert!(loaded.iter().any(|name| name == "Blizzard_HybridMinimap"));
            run(env);
        },
    );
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
"#;

#[test]
fn hybrid_minimap_restores_rotation_policy_when_hidden() {
    with_hybrid(|env| env.exec(HYBRID_ROTATION).unwrap());
}

const HYBRID_ROTATION: &str = r#"
    HybridMinimap:Hide()
    HybridMinimap:Show()
    assert(C_Minimap.IsRotateMinimapIgnored(), 'shown hybrid minimap ignores rotation')
    HybridMinimap:Hide()
    assert(not C_Minimap.IsRotateMinimapIgnored(), 'hidden hybrid minimap restores rotation policy')
"#;

const HYBRID_SIZE: &str = r#"
    local width, height = C_Map.GetMapWorldSize(%MAP%)
    assert(math.abs(width - %WIDTH%) < 0.003 and math.abs(height - %HEIGHT%) < 0.003,
        'map dimensions must be world yards, not art pixels')
    A_Admin.SetMinimapViewRadius(250)
    assert(HybridMinimap:SetMapID(%MAP%))
    local actual = HybridMinimap.MapCanvas:GetWidth()
    local expected = Minimap:GetWidth() * %WIDTH% / 500
    assert(math.abs(actual - expected) < 0.01, 'hybrid canvas width follows world extent')
"#;

#[test]
fn hybrid_minimap_scales_two_maps_in_world_yards() {
    with_hybrid(|env| {
        for (map, width, height) in MAPS {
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

const HIGHLIGHT_INPUT: &str = r#"
    if A_Admin.SetMapHighlightTextures then
        A_Admin.SetMapHighlightTextures(%FIRST%, '{"hover":[{"bounds":[0,0,1,1],"atlas":"TaxiNode","uv":[0.75,1],"rect":[0.1,0.1,0.2,0.2]}],"pulse":{"atlas":"TaxiNode","uv":[0.5,1],"rect":[0.1,0.1,0.2,0.2]}}')
        A_Admin.SetMapHighlightTextures(%SECOND%, '{"hover":[{"bounds":[0,0,1,1],"atlas":"TaxiNode","uv":[1,0.75],"rect":[0.2,0.2,0.3,0.3]}],"pulse":{"atlas":"TaxiNode","uv":[1,0.5],"rect":[0.2,0.2,0.3,0.3]}}')
    end
    OpenWorldMap(%FIRST%)
"#;

const PULSE_CHECK: &str = r#"
    for _, row in ipairs({{%FIRST%,0.5},{%SECOND%,1}}) do
        WorldMapFrame:SetMapID(row[1])
        local pin = assert(WorldMapFrame:EnumeratePinsByTemplate('MapHighlightPinTemplate')())
        local _, _, _, _, right = pin.PulseTexture:GetTexCoord()
        assert(pin.PulseTexture:GetAtlas() == 'TaxiNode' and right == row[2],
            'original pulse texture must use the selected map record')
    end
"#;

const HOVER_CHECK: &str = r#"
    for _, row in ipairs({{%FIRST%,0.75},{%SECOND%,1}}) do
        WorldMapFrame:SetMapID(row[1])
        local canvas = WorldMapFrame.ScrollContainer.Child
        local x, y = canvas:GetCenter()
        local scale = canvas:GetEffectiveScale()
        SetCursorPosition(x * scale, y * scale)
        local pin = assert(WorldMapFrame:EnumeratePinsByTemplate('MapHighlightPinTemplate')())
        assert(pin:IsMouseOver(), 'cursor should be over the original highlight pin')
        pin:GetScript('OnUpdate')(pin, 0)
        local _, _, _, _, right = pin.HighlightTexture:GetTexCoord()
        assert(pin.HighlightTexture:IsShown() and right == row[2],
            'original hover texture must use the selected map record')
    end
"#;

fn check_maps(env: &WowLuaEnv, script: &str) {
    let script = script
        .replace("%FIRST%", &MAPS[0].0.to_string())
        .replace("%SECOND%", &MAPS[1].0.to_string());
    env.exec(&script).unwrap();
}

#[test]
fn world_map_renders_distinct_pulse_textures() {
    with_world_map(|env| {
        check_maps(env, HIGHLIGHT_INPUT);
        check_maps(env, PULSE_CHECK);
    });
}

#[test]
fn world_map_renders_distinct_mouseover_textures() {
    with_world_map(|env| {
        check_maps(env, HIGHLIGHT_INPUT);
        check_maps(env, HOVER_CHECK);
    });
}

const GOSSIP_POI: &str = r#"
    if A_Admin.SetMinimapPoiTextureCoords then
        A_Admin.SetMinimapPoiTextureCoords(3, 0.25, 0.375, 0, 0.125)
        A_Admin.SetMinimapPoiTextureCoords(7, 0.75, 0.875, 0.125, 0.25)
    end
    A_Admin.SetGossipPoi(%FIRST%, 401, 'First gossip', 0.2, 0.8, nil, 3)
    A_Admin.SetGossipPoi(%SECOND%, 402, 'Second gossip', 0.7, 0.3, nil, 7)
    OpenWorldMap(%FIRST%)
    for _, row in ipairs({{%FIRST%,0.25,0.375},{%SECOND%,0.75,0.875}}) do
        WorldMapFrame:SetMapID(row[1])
        local pin = assert(WorldMapFrame:EnumeratePinsByTemplate('GossipPinTemplate')())
        local left, _, _, _, right = pin.Texture:GetTexCoord()
        assert(left == row[2] and right == row[3], 'gossip pin must crop the selected icon')
    end
"#;

#[test]
fn world_map_gossip_pins_crop_two_sprite_indices() {
    with_world_map(|env| check_maps(env, GOSSIP_POI));
}

#[cfg(feature = "client-retail")]
const CROSS_FACTION: &str = r#"
    A_Admin.SetLfgQueueData({
        {categoryID=LE_LFG_CATEGORY_LFD, entryID=1203, hideName=false, allowCrossFaction=false},
        {categoryID=LE_LFG_CATEGORY_LFD, entryID=1204, hideName=false, allowCrossFaction=true, premadeLaunchCount=3},
        {categoryID=LE_LFG_CATEGORY_LFD, entryID=1205, hideName=false, allowCrossFaction=true},
    }, {})
    A_Admin.SetPartySize(1)
    assert(LFG_TryGetCrossFactionQueueFailureMessage({1203}) == ERR_LFG_NO_CROSS_FACTION_PARTIES)
    assert(LFG_TryGetCrossFactionQueueFailureMessage({1205}) == nil)
    assert(LFG_TryGetCrossFactionQueueFailureMessage({1204}) == CROSS_FACTION_RAID_DUNGEON_FINDER_NOT_ENOUGH_MEMBERS_ERROR)
    assert(LFG_TryGetCrossFactionQueueFailureMessage({1203,1204}) == ERR_LFG_NO_CROSS_FACTION_PARTIES_MULTIPLE)
    A_Admin.SetPartySize(2)
    assert(LFG_TryGetCrossFactionQueueFailureMessage({1204}) == nil)
"#;

#[cfg(feature = "client-retail")]
#[test]
fn group_finder_distinguishes_queue_policy_and_live_premade_size() {
    with_blizzard_addon_startup_shape(&["Blizzard_GroupFinder"], &[], |env, loaded| {
        assert!(loaded.iter().any(|name| name == "Blizzard_GroupFinder"));
        env.exec(CROSS_FACTION).unwrap();
    });
}

const SHIELD: &str = r#"
    local function hasBlockRow(item)
        A_Admin.EquipItem(17, item)
        A_Admin.SetPlayerBlockChance(12.5)
        PaperDollFrame_UpdateStats()
        for row in CharacterStatsPane.statsFramePool:EnumerateActive() do
            if row.Label:GetText() == STAT_FORMAT:format(STAT_BLOCK) then return true end
        end
        return false
    end
    ToggleCharacter('PaperDollFrame')
    assert(hasBlockRow(%SHIELD%), 'shield should show the block row')
    assert(not hasBlockRow(25), 'a weapon in the offhand should hide the block row')
"#;

#[test]
fn paper_doll_displays_block_for_shield_but_not_weapon() {
    with_blizzard_addon_startup_shape(&["Blizzard_UIPanels_Game"], &[], |env, loaded| {
        assert!(loaded.iter().any(|name| name == "Blizzard_UIPanels_Game"));
        let shield_id = if cfg!(feature = "client-retail") {
            "249921"
        } else {
            "2217"
        };
        env.exec(&SHIELD.replace("%SHIELD%", shield_id)).unwrap();
    });
}
