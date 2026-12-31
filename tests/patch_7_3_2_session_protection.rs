//! Source contract: insecure Logout/Quit must not mutate existing session state.
//! Native notification/error text and logout countdown timing are not claimed.
#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::globals::real::session_exit::LogoutState;

pub(crate) fn assert_insecure_session_actions_blocked(env: &WowLuaEnv) {
    let mut observations = serde_json::Map::new();
    for symbol in ["Logout", "Quit"] {
        {
            let mut state = env.state().borrow_mut();
            state.is_logged_in = true;
            state.simulator_exit_requested = false;
        }
        let code = format!(
            r#"
            local taint
            local events = {{}}
            local frame = CreateFrame('Frame')
            frame:RegisterEvent('ADDON_ACTION_FORBIDDEN')
            frame:SetScript('OnEvent', function(_, event, addon, action)
                events[#events + 1] = {{event, addon, action}}
            end)
            local invoke = function()
                taint = debug.getstacktaint()
                {symbol}()
            end
            debug.setobjecttaint(invoke, 'Patch732Addon')
            local succeeded = pcall(invoke)
            assert(#events == 1, 'expected one forbidden-action event')
            assert(events[1][1] == 'ADDON_ACTION_FORBIDDEN')
            assert(events[1][2] == 'Patch732Addon')
            assert(events[1][3] == '{symbol}()')
            frame:UnregisterAllEvents()
            return succeeded, taint
            "#
        );
        let (allowed, taint): (bool, String) =
            env.eval(&code).expect("probe insecure session action");
        assert_eq!(taint, "Patch732Addon", "probe must execute as addon code");
        let state = env.state().borrow();
        let unchanged = state.logout == LogoutState::None && !state.simulator_exit_requested;
        observations.insert(
            symbol.to_string(),
            serde_json::json!({"call_succeeded": allowed, "state_unchanged": unchanged,
                               "taint": taint, "ok": allowed && unchanged}),
        );
    }
    if let Ok(path) = std::env::var("P732_PROTECTION_OUT") {
        std::fs::write(path, serde_json::to_string_pretty(&observations).unwrap())
            .expect("write protection observations");
    }
    assert!(
        observations.values().all(|row| row["ok"] == true),
        "insecure session actions must be blocked before mutation: {observations:?}"
    );
}

#[test]
fn patch_7_3_2_bare_insecure_session_actions_are_blocked() {
    let env = WowLuaEnv::new().expect("create environment");
    assert_insecure_session_actions_blocked(&env);
}

#[test]
fn patch_7_3_2_secure_session_actions_preserve_existing_transitions() {
    for symbol in ["Logout", "Quit"] {
        let env = WowLuaEnv::new().expect("create environment");
        assert_insecure_session_actions_blocked(&env);
        env.exec(&format!("assert(issecure()); {symbol}()"))
            .expect("secure session action");
        let state = env.state().borrow();
        assert_eq!(state.logout != LogoutState::None, symbol == "Logout");
        assert_eq!(state.simulator_exit_requested, symbol == "Quit");
    }
}

/// The click before this has requested a logout.
fn assert_popup_cancels_a_logout(env: &WowLuaEnv) {
    env.state().borrow_mut().player.is_resting = false;
    env.fire_on_update(0.5).unwrap();
    env.exec("select(2, StaticPopup_Visible('CAMP')):GetButton1():Click()")
        .expect("cancel in the stock popup");
    assert_eq!(env.state().borrow().logout, LogoutState::None);
}

/// VERIFIED (answer 641): the popup counts for itself and calls `CancelLogout` at its end.
fn assert_logout_completes_before_the_popup_cancels(env: &WowLuaEnv) {
    env.exec("Logout()").unwrap();
    for _ in 0..39 {
        env.fire_on_update(0.5).unwrap();
    }
    assert!(matches!(
        env.state().borrow().logout,
        LogoutState::Camping { .. }
    ));
    env.exec("assert(StaticPopup_Visible('CAMP'))").unwrap();
    for _ in 0..3 {
        env.fire_on_update(0.5).unwrap();
    }
    env.exec("assert(not StaticPopup_Visible('CAMP'))").unwrap();
    assert_eq!(env.state().borrow().logout, LogoutState::Due);
}

prefork_full_ui_case! {
fn patch_7_3_2_cached_menu_logout_preserves_transition(env: &WowLuaEnv) {
    env.state().borrow_mut().is_logged_in = true;
    env.exec(r#"
        GameMenuFrame:Show()
        local logoutButton
        for button in GameMenuFrame.buttonPool:EnumerateActive() do
            if button:GetText() == GameMenuFrame:GetLogoutText() then
                logoutButton = button
                break
            end
        end
        assert(logoutButton, 'logout button should exist')
        logoutButton:GetScript('OnClick')(logoutButton, 'LeftButton', false)
    "#).expect("secure Blizzard logout click should execute");
    assert_eq!(env.state().borrow().logout, LogoutState::Requested);
    assert!(!env.state().borrow().simulator_exit_requested);
    assert_popup_cancels_a_logout(env);
    assert_logout_completes_before_the_popup_cancels(env);
}
}

prefork_full_ui_case! {
fn patch_7_3_2_cached_session_popups_preserve_existing_actions(env: &WowLuaEnv) {
    env.exec(r#"
        local dialog = { timeleft = 20 }
        StaticPopupDialogs.QUIT.OnAccept(dialog)
        assert(dialog.timeleft == 0, 'quit acceptance should clear timer')
    "#).expect("Blizzard quit popup should call ForceQuit");
    assert!(env.state().borrow().simulator_exit_requested);
    {
        let mut state = env.state().borrow_mut();
        state.simulator_exit_requested = false;
        state.is_logged_in = true;
    }
    // Cancellation retains its existing no-op contract; no countdown model claim.
    env.exec(r#"
        StaticPopupDialogs.CAMP.OnAccept({})
        StaticPopupDialogs.CAMP.OnCancel({})
        StaticPopupDialogs.QUIT.OnHide({timeleft = 20, Hide = function(self) self.hidden = true end})
    "#).expect("Blizzard camp/quit cancellation should remain callable");
    assert!(env.state().borrow().is_logged_in);
    assert!(!env.state().borrow().simulator_exit_requested);
}
}

prefork_full_ui_case! {
fn patch_7_3_2_cached_insecure_session_actions_are_blocked(env: &WowLuaEnv) {
    let errors_before = env.state().borrow().lua_errors.len();
    assert_insecure_session_actions_blocked(env);
    assert_eq!(env.state().borrow().lua_errors.len(), errors_before);
}
}
