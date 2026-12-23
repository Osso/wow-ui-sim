//! The original Mists login loads Blizzard_CombatLog; its panel replays the host history.
#![cfg(feature = "client-mists")]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::startup::fire_startup_events_for_screen;

fn logged_in_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("initialize Mists globals");
    env.set_screen_size(1024.0, 768.0);
    env.set_screen_mode(ScreenKind::Game);
    env.state().borrow_mut().addon_base_paths = vec![crate::common::blizzard_ui_dir()];
    wow_ui_sim::xml::register_intrinsic_templates();
    crate::common::load_game_startup_inventory(&env);
    env.apply_post_load_workarounds();
    fire_startup_events_for_screen(&env, ScreenKind::Game);
    let errors = env.state().borrow().lua_errors.clone();
    assert!(errors.is_empty(), "login errors: {errors:?}");
    env
}

/// Host records in the `GetCurrentEventInfo` layout: my hit for 4001, then a hit
/// on me for 5002. The two default filter buttons each select one of them.
const PANEL_LUA: &str = r##"
local errors = {}
seterrorhandler(function(message) errors[#errors + 1] = tostring(message) end)
assert(C_AddOns.IsAddOnLoaded("Blizzard_CombatLog"), "UIParent PLAYER_LOGIN loads the combat log")

local ME, MOB = UnitGUID("player"), "Creature-0-1-1-1-99-0000000001"
local MINE, HOSTILE = 0x511, 0x10a48
local function swing(time, fromMe, amount)
    if fromMe then
        return {time, "SWING_DAMAGE", false, ME, "Me", MINE, 0, MOB, "Target Dummy", HOSTILE, 0,
            amount, 0, 1, 0, 0, 0, false, false, false}
    end
    return {time, "SWING_DAMAGE", false, MOB, "Target Dummy", HOSTILE, 0, ME, "Me", MINE, 0,
        amount, 0, 1, 0, 0, 0, false, false, false}
end
local function shown()
    local amounts = {}
    for index = 1, ChatFrame2:GetNumMessages() do
        local text = ChatFrame2:GetMessageInfo(index)
        amounts[index] = text:find("4001") and "dealt" or text:find("5002") and "taken" or "?"
    end
    return table.concat(amounts, ",")
end
local function expect(label, expected, actual)
    assert(expected == actual, label .. ": expected " .. tostring(expected) .. ", got " .. tostring(actual))
end

ChatFrame2Tab:Click("LeftButton")
FCF_DockUpdate()
expect("combat log shown", true, ChatFrame2:IsVisible())
expect("filter bar shown", true, CombatLogQuickButtonFrame_Custom:IsVisible())
expect("shown log enables its events", true, C_CombatLog.AreFilteredEventsEnabled())

A_Admin.SetCombatLogEntries({swing(1, true, 4001)})
A_Admin.FireEvent("COMBAT_LOG_EVENT")
A_Admin.SetCombatLogEntries({swing(1, true, 4001), swing(2, false, 5002)})
A_Admin.FireEvent("COMBAT_LOG_EVENT")
expect("live messages", "dealt,taken", shown())

CombatLogQuickButtonFrameButton1:Click()
expect("My actions", "dealt", shown())
expect("My actions count", 1, C_CombatLog.GetEntryCount())
expect("legacy count alias", 1, CombatLogGetNumEntries())
CombatLogQuickButtonFrameButton2:Click()
expect("What happened to me?", "taken", shown())
expect("unfiltered count", 2, C_CombatLog.GetEntryCount(true))
expect("refilter finished", false, CombatLogUpdateFrame.refiltering)

C_CombatLog.ClearEntries()
Blizzard_CombatLog_Refilter()
expect("cleared", "", shown())
expect("no entry after clear", 0, select("#", C_CombatLog.GetCurrentEntryInfo()))
expect("newest after clear", false, C_CombatLog.SeekToNewestEntry())
expect("Lua errors", "", table.concat(errors, " | "))
"##;

#[test]
fn combat_log_panel_shows_live_messages_and_filters_the_history() {
    crate::common::with_timeout(180, || {
        logged_in_env()
            .exec(PANEL_LUA)
            .expect("original combat log panel");
    });
}
