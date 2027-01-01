//! The stock battlemaster window of Wrath (`FrameXML/BattlefieldFrame.lua`).
#![cfg(feature = "client-wrath")]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;

fn started_game() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Lua environment");
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, ScreenKind::Game);
    env
}

/// The battlemaster offers this battleground with the instances 11 and 12.
fn open_battlemaster(env: &WowLuaEnv, battleground: &str) {
    env.state().borrow_mut().lua_errors.clear();
    env.exec(&format!(
        "A_Admin.OpenBattlemaster('{battleground}', true, 11, 12)"
    ))
    .expect("battlemaster window");
}

#[test]
fn the_stock_window_joins_the_selected_instance() {
    let env = started_game();
    open_battlemaster(&env, "Warsong Gulch");
    env.exec(include_str!("wrath_battlemaster_window/window.lua"))
        .expect("join through the stock window");
    assert_eq!(env.state().borrow().lua_errors, Vec::<String>::new());
}

#[test]
fn the_stock_window_shows_the_rewards_of_the_random_battleground() {
    let env = started_game();
    open_battlemaster(&env, "Random Battleground");
    env.exec(
        r#"
        local rewards = BattlefieldFrameInfoScrollFrameChildFrameRewardsInfo
        assert(BattlefieldFrame:IsShown() and rewards:IsShown())
        assert(rewards.title:GetText() == RANDOM_BATTLEGROUND)
        assert(not rewards.winReward.honorSymbol:IsShown(), "no reward amount is modeled")
        "#,
    )
    .expect("random battleground");
    assert_eq!(env.state().borrow().lua_errors, Vec::<String>::new());
}

#[test]
fn a_new_battleground_request_drops_the_old_instances() {
    let env = started_game();
    open_battlemaster(&env, "Warsong Gulch");
    env.exec(
        r#"
        SetSelectedBattlefield(2)
        for index = 1, GetNumBattlegroundTypes() do
            if GetBattlegroundInfo(index) == "Arathi Basin" then
                RequestBattlegroundInstanceInfo(index)
            end
        end
        assert(GetBattlefieldInfo() == "Arathi Basin")
        assert(GetNumBattlefields() == 0 and GetSelectedBattlefield() == 0)
        "#,
    )
    .expect("new request");
}

#[test]
fn closing_the_window_ends_the_talk_once() {
    let env = started_game();
    env.exec(
        r#"
        closed = 0
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("BATTLEFIELDS_CLOSED")
        frame:SetScript("OnEvent", function() closed = closed + 1 end)
        CloseBattlefield()
        assert(closed == 0, "no battlemaster")
        "#,
    )
    .expect("no window");
    open_battlemaster(&env, "Warsong Gulch");
    env.exec(
        r#"
        assert(BattlefieldFrame:IsShown())
        HideUIPanel(BattlefieldFrame)
        assert(closed == 1, closed)
        CloseBattlefield()
        assert(closed == 1, closed)
        "#,
    )
    .expect("close the window");
    assert_eq!(env.state().borrow().lua_errors, Vec::<String>::new());
}
