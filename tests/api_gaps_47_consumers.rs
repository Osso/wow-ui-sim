#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;
use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(feature = "client-retail")]
const MAPS: (i32, i32) = (1, 37);
#[cfg(feature = "client-wowforever")]
const MAPS: (i32, i32) = (1411, 1429);

const TOOLTIP_LINES: &str = r#"
    local function hasLine(expected)
        for i = 1, GameTooltip:NumLines() do
            local line = _G['GameTooltipTextLeft' .. i]
            if line and line:GetText() == expected then return true end
        end
        return false
    end
"#;

fn run_map(script: &str) {
    let roots = [
        "Blizzard_WorldMap",
        "Blizzard_FrameXML",
        "Blizzard_UIParentPanelManager",
    ];
    with_blizzard_addon_startup_shape(&roots, &[], |env, loaded| {
        for root in roots {
            assert!(
                loaded.iter().any(|name| name == root),
                "{root} must be selected"
            );
        }
        env.exec(&format!(
            "local a,b = {},{}\n{TOOLTIP_LINES}\n{script}",
            MAPS.0, MAPS.1
        ))
        .unwrap();
    });
}

#[test]
fn invasion_pin_displays_supplied_position_title_and_minutes() {
    run_map(INVASION);
}

const INVASION: &str = r#"
    A_Admin.SetQuestMapSnapshot(([[{"invasions":{"%d":741,"%d":742},"invasionDetails":{
        "741":{"name":"Crossroads pressure","x":0.21,"y":0.45,"atlasName":"racing","secondsLeft":747},
        "742":{"name":"Forest breach","x":0.62,"y":0.55,"atlasName":"racing","secondsLeft":2013}}}]]):format(a,b))
    ToggleWorldMap()
    for _,row in ipairs({{a,0.21,0.45,"Crossroads pressure",12}, {b,0.62,0.55,"Forest breach",33}}) do
        WorldMapFrame:SetMapID(row[1])
        local pin = assert(WorldMapFrame:EnumeratePinsByTemplate('InvasionPinTemplate')(), 'missing invasion pin')
        local x,y = pin:GetPosition()
        assert(math.abs(x-row[2]) < 0.001 and math.abs(y-row[3]) < 0.001, 'wrong invasion position')
        assert(not pin:IsMouseClickEnabled(), 'hover must not enable mouse clicks')
        local enter = assert(pin:GetScript('OnEnter'), 'MapCanvas must install the inherited hover handler')
        enter(pin)
        assert(GameTooltip:IsShown() and GameTooltip:GetLeftLine(1):GetText() == row[4], 'wrong visible invasion title')
        assert(hasLine((BONUS_OBJECTIVE_TIME_LEFT:format(SecondsToTime(row[5]*60)):gsub('|4(.-):(.-);', '%2'))), 'wrong remaining time')
        pin:GetScript('OnLeave')(pin)
    end
"#;

#[test]
fn original_quest_offer_tracks_hidden_quest_mask() {
    run_map(HIDDEN_QUEST);
}

const HIDDEN_QUEST: &str = r#"
    A_Admin.SetQuestMapSnapshot(([[{"offers":[{"mapID":%d,"questID":80319,"questLineID":95,
      "questName":"An old trail","x":0.27,"y":0.44,"forceVisible":true,"presentation":{"hidden":true}}]}]]):format(a))
    ToggleWorldMap()
    local function showsOffer()
        WorldMapFrame:SetMapID(b)
        WorldMapFrame:SetMapID(a)
        for pin in WorldMapFrame:EnumeratePinsByTemplate('QuestOfferPinTemplate') do
            if pin.questID == 80319 then return true end
        end
        return false
    end
    local trivial
    for index = 1,C_Minimap.GetNumTrackingTypes() do
        if C_Minimap.GetTrackingFilter(index).filterID == Enum.MinimapTrackingFilter.TrivialQuests then
            trivial = index
        end
    end
    assert(trivial, 'the selected catalog must expose Trivial Quests')
    C_Minimap.SetTracking(trivial, false)
    assert(not showsOffer(), 'the disabled tracking bit must hide this offer')
    C_Minimap.SetTracking(trivial, true)
    assert(showsOffer(), 'enabling Trivial Quests must reveal this offer')
"#;

#[test]
fn original_performance_tooltip_distinguishes_endpoint_ip_families() {
    let env = selected_game_ui::load_selected_game_ui(
        "",
        &["Blizzard_MicroMenu", "Blizzard_PerformanceBar"],
    );
    env.exec(&format!("{TOOLTIP_LINES}\n{PERFORMANCE}"))
        .unwrap();
}

const PERFORMANCE: &str = r#"
    SetCVar('useIPv6', 1)
    local button = MainMenuMicroButton
    for _,row in ipairs({{1,2,'IPv4','IPv6'}, {2,1,'IPv6','IPv4'}}) do
        A_Admin.SetPerformanceIpTypes(row[1],row[2])
        button:GetScript('OnEnter')(button)
        button:GetScript('OnUpdate')(button, 0.016)
        assert(hasLine(MAINMENUBAR_PROTOCOLS_LABEL:format(row[3],row[4])), 'wrong home/world IP families')
        button:GetScript('OnLeave')(button)
    end
"#;

#[cfg(feature = "client-retail")]
#[test]
fn original_performance_tooltip_bounds_addon_cpu_shares() {
    let roots = [
        "Blizzard_MicroMenu",
        "Blizzard_PerformanceBar",
        "Blizzard_AddOnList",
    ];
    let env = selected_game_ui::load_selected_game_ui("", &roots);
    env.exec(&format!("local expectSample = false\n{PERFORMANCE_CPU}"))
        .unwrap();
    for elapsed in [0.000_001, 0.016] {
        env.fire_on_update(elapsed).unwrap();
        env.exec(&format!("local expectSample = true\n{PERFORMANCE_CPU}"))
            .unwrap();
    }
}

#[cfg(feature = "client-retail")]
const PERFORMANCE_CPU: &str = r#"
    SetCVar('addonPerformanceMsgWarning', '0')
    local button = MainMenuMicroButton
    button:GetScript('OnEnter')(button)
    button:GetScript('OnUpdate')(button, 0.016)
    local function readPercentage(formatString)
        local prefix = formatString:format('')
        for i = 1, GameTooltip:NumLines() do
            local row = _G['GameTooltipTextLeft' .. i]
            local text = row and row:GetText()
            if text and text:sub(1, #prefix) == prefix then
                return tonumber(text:sub(#prefix + 1):match('^(%d+%.?%d*)%%$'))
            end
        end
    end
    for _,label in ipairs({ADDON_LIST_PERFORMANCE_AVERAGE_CPU, ADDON_LIST_PERFORMANCE_PEAK_CPU}) do
        local pct = readPercentage(label)
        if expectSample then
            assert(pct and pct > 0 and pct <= 100, 'wrong visible CPU share: ' .. tostring(pct))
        else
            assert(not pct, 'no CPU share before the first profiler sample')
        end
    end
    button:GetScript('OnLeave')(button)
"#;

fn toast_env() -> WowLuaEnv {
    selected_game_ui::load_selected_game_ui("", &["Blizzard_FrameXML", "Blizzard_UIPanels_Game"])
}

const TOAST_INPUTS: &str = r#"
    local function toast(id, title)
        return ([[{"eventToastID":%d,"title":"%s","subtitle":"","instructionText":"","iconFileID":134400,
            "link":"","eventType":%d,"displayType":%d,"uiTextureKit":"","sortOrder":0,"flags":0}]]):format(
                id,title,Enum.EventToastEventType.LevelUp,Enum.EventToastDisplayType.NormalSingleLine)
    end
"#;

#[test]
fn event_toast_advances_to_second_notice_after_original_animation() {
    let env = toast_env();
    env.exec(&format!("{TOAST_INPUTS}\n{QUEUE_INPUTS}"))
        .unwrap();
    env.fire_event("DISPLAY_EVENT_TOASTS").unwrap();
    env.exec(QUEUE_ASSERTIONS).unwrap();
}

const QUEUE_INPUTS: &str = r#"
    A_Admin.SetEventToastSnapshot(('{"queue":[%s,%s]}'):format(toast(501,'First arrival'),toast(502,'Second arrival')))
"#;

const QUEUE_ASSERTIONS: &str = r#"
    local manager = EventToastManagerFrame
    local function expectTitle(title)
        local toast = manager.currentDisplayingToast
        assert(manager:IsShown() and toast and toast.Title:GetText() == title, 'expected visible toast: ' .. title)
    end
    expectTitle('First arrival')
    manager.hideAnim:GetScript('OnFinished')(manager.hideAnim)
    expectTitle('Second arrival')
    manager.hideAnim:GetScript('OnFinished')(manager.hideAnim)
    assert(not manager:IsShown(), 'manager must hide when queue is empty')
"#;

#[test]
fn original_level_link_displays_the_corresponding_notice() {
    let env = toast_env();
    env.exec(&format!("{TOAST_INPUTS}\n{LEVEL_LINKS}")).unwrap();
}

const LEVEL_LINKS: &str = r#"
    -- Mainline/ItemRefHandlers.lua:54: this rule is active on Forever and closes the level link.
    A_Admin.SetGameRule('ChatLinkLevelToastsDisabled', nil)
    A_Admin.SetEventToastSnapshot(('{"levels":{"17":[%s],"24":[%s]}}'):format(toast(511,'Level seventeen'),toast(512,'Level twenty-four')))
    for _,row in ipairs({{17,'Level seventeen'},{24,'Level twenty-four'}}) do
        LinkUtil.ProcessLink(('levelup:%d:0:0'):format(row[1]), '', {})
        local side = EventToastManagerSideDisplay
        assert(side:IsShown() and side.lastToastFrame and side.lastToastFrame.Title:GetText() == row[2],
            'level link displayed the wrong notice: ' .. row[1])
    end
"#;

#[cfg(feature = "client-retail")]
#[test]
fn original_turn_strafe_dialog_switches_both_styles() {
    let env =
        selected_game_ui::load_selected_game_ui(TURN_STRAFE_INPUTS, &["Blizzard_RPE_TurnStrafe"]);
    env.exec(TURN_STRAFE_DIALOG).unwrap();
}

#[cfg(feature = "client-retail")]
const TURN_STRAFE_INPUTS: &str = r#"
    SetCVar('accountNeedsTurnStrafeDialog', 1)
    SetCVar('characterNeedsTurnStrafeDialog', 0)
    SetBinding('A','STRAFELEFT'); SetBinding('D','STRAFERIGHT')
"#;

#[cfg(feature = "client-retail")]
const TURN_STRAFE_DIALOG: &str = r#"
    local frame = EnumerateFrames()
    while frame and not (frame:IsShown() and frame.LegacyFrame and frame.ModernFrame) do
        frame = EnumerateFrames(frame)
    end
    assert(frame, 'login did not show the selected turn/strafe dialog')
    assert(frame.ModernFrame.ActiveLabel:IsShown(), 'startup must classify the working Modern pair')
    for _,row in ipairs({{frame.LegacyFrame,frame.ModernFrame,'TURNLEFT','TURNRIGHT'},
        {frame.ModernFrame,frame.LegacyFrame,'STRAFELEFT','STRAFERIGHT'}}) do
        assert(row[1].ActivateButton:IsShown(), 'the other preset must be available')
        row[1].ActivateButton:Click()
        assert(row[1].ActiveLabel:IsShown() and not row[2].ActiveLabel:IsShown(), 'wrong active style label')
        assert(GetBindingAction('A') == row[3] and GetBindingAction('D') == row[4], 'movement bindings did not change')
    end
"#;
