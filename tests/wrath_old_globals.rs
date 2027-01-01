//! Globals that only the stock 3.3.5 files call: video options, map arrows, the totem bar, the old
//! math names and the raid browser.
#![cfg(feature = "client-wrath")]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::startup::fire_startup_events_for_screen;

fn run(lua: &str) {
    WowLuaEnv::new()
        .expect("Lua environment")
        .exec(lua)
        .unwrap();
}

/// `UIFrameFlash` and `Blizzard_Calendar.lua:95` call these; the angles are degrees.
#[test]
fn old_math_and_string_names_are_global() {
    run(r#"
        assert(math.abs(sin(90) - 1) < 1e-9 and math.abs(cos(180) + 1) < 1e-9)
        assert(math.abs(atan2(1, 1) - 45) < 1e-9 and math.abs(acos(0) - 90) < 1e-9)
        assert(math.abs(tan("45") - 1) < 1e-9 and PI == math.pi)
        assert(not pcall(sin) and not pcall(atan2, 1))
        assert(mod(7, 4) == 3 and floor(1.5) == 1 and max(1, 3) == 3)
        assert(strfind("stock", "ock") == 3 and strmatch("a7", "%d") == "7")
        assert(gsub("aa", "a", "b") == "bb" and strrev("ab") == "ba")
    "#);
}

#[test]
fn the_wintergrasp_queue_opens_before_the_battle() {
    run(r#"
        A_Admin.SetOutdoorPvPWait(123, 3600)
        assert(not CanQueueForWintergrasp())
        A_Admin.SetOutdoorPvPWait(123, 600)
        assert(CanQueueForWintergrasp() == 1)
        A_Admin.SetOutdoorPvPWait(123)
        assert(CanQueueForWintergrasp() == 1 and GetWintergraspWaitTime() == nil)
    "#);
}

#[test]
fn a_raid_search_stays_selected_until_the_player_leaves() {
    run(r#"
        assert(SearchLFGGetJoinedID() == nil)
        SearchLFGJoin(2, 159)
        assert(SearchLFGGetJoinedID() == 159 and SearchLFGGetNumResults() == 0)
        SearchLFGLeave()
        assert(SearchLFGGetJoinedID() == nil)
    "#);
}

fn stock_ui() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Lua environment");
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    fire_startup_events_for_screen(&env, ScreenKind::Game);
    env
}

#[test]
fn stock_consumers_read_the_client_values() {
    let env = stock_ui();
    env.exec(VIDEO_OPTIONS).expect("video options");
    env.exec(MAP_ARROW).expect("world map arrow");
    env.exec(TOTEM_BAR).expect("totem bar");
}

const VIDEO_OPTIONS: &str = r#"
    local cursor = VideoOptionsResolutionPanelHardwareCursor
    cursor:Enable()
    assert(cursor:IsEnabled() == 1, "the card has a hardware cursor")

    local samples = VideoOptionsResolutionPanelMultiSampleDropDown
    samples.SetValue(samples, 3)
    samples.RefreshValue(samples)
    assert(samples.value == 3)
    assert(UIDropDownMenu_GetText(samples) == format(MULTISAMPLING_FORMAT_STRING, 24, 24, 4))
    assert(GetCVar("gxMultisample") == "4")
    assert(not pcall(SetMultisampleFormat, 9))

    local terrain = VideoOptionsEffectsPanelTerrainDetail
    assert(terrain:GetCurrentValue() == 1)
    SetTerrainMip(0)
    assert(terrain:GetCurrentValue() == 0)

    local low, high = AudioOptionsSoundPanelSoundChannels:GetMinMaxValues()
    assert(low == 32 and high == 64, "the option row has the limits")
"#;

const MAP_ARROW: &str = r#"
    assert(PlayerArrowFrame:GetParent() == WorldMapFrame)
    assert(PlayerArrowEffectFrame:GetObjectType() == "Model")
    ShowWorldMapArrowFrame(nil)
    assert(not PlayerArrowFrame:IsShown() and not PlayerArrowEffectFrame:IsShown())
    PositionWorldMapArrowFrame("CENTER", "WorldMapDetailFrame", "TOPLEFT", 40, -30)
    ShowWorldMapArrowFrame(1)
    local point, relative, relativePoint, x, y = PlayerArrowFrame:GetPoint(1)
    assert(PlayerArrowFrame:IsShown() and PlayerArrowFrame:GetNumPoints() == 1)
    assert(point == "CENTER" and relative == WorldMapDetailFrame and relativePoint == "TOPLEFT")
    assert(x == 40 and y == -30)
    A_Admin.SetPlayerFacing(math.pi / 2)
    UpdateWorldMapArrowFrames()
    local texture = PlayerArrowFrame:GetRegions()
    assert(math.abs(texture:GetRotation() - math.pi / 2) < 1e-4)
"#;

/// `ActionButton.lua:146`: the first totem action is the slot 133.
const TOTEM_BAR: &str = r#"
    local button = CreateFrame("CheckButton", "TotemProbe", UIParent)
    button:SetID(1)
    button.buttonType = "MULTICASTACTIONBUTTON"
    assert(ActionButton_CalculateAction(button) == 133)
"#;
