//! The spectated player and the calls that follow it (docs/specs/spectating-ui.md).
#![cfg(modern_retail_api)]

use crate::common::event_log;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;

fn env_with_log() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    event_log::install(&env);
    env
}

#[test]
fn the_spectated_player_has_a_name_and_items() {
    let env = env_with_log();
    env.exec(
        r##"
        local info = C_SpectatingUI.GetSpectateTargetInfo()
        assert(info.targetName == "" and #info.itemIds == 0)
        assert(select("#", C_SpectatingUI.GetSpectatingPlayerSpellItemQuality(83)) == 0)

        A_Admin.SetSpectateTarget("Birch", 19019, 6948)
        A_Admin.SetSpectateItemQuality(83, 4)
        info = C_SpectatingUI.GetSpectateTargetInfo()
        assert(info.targetName == "Birch" and info.itemIds[1] == 19019 and info.itemIds[2] == 6948)
        assert(C_SpectatingUI.IsSpectating())
        assert(C_SpectatingUI.GetSpectatingPlayerSpellItemQuality("83") == 4)
        assert(C_SpectatingUI.GetSpectatingPlayerSpellItemQuality(1) == 0)
        "##,
    )
    .unwrap();
    assert_eq!(event_log::take(&env), ["SPECTATE_TARGET_INFO_UPDATED"]);
}

#[test]
fn the_end_of_spectating_is_announced_even_without_a_player() {
    let env = env_with_log();
    env.exec("C_SpectatingUI.LeaveSpectateMode()").unwrap();
    assert_eq!(event_log::take(&env), ["SPECTATE_END"]);
    env.exec(
        r#"
        A_Admin.SetSpectateTarget("Birch")
        C_SpectatingUI.LeaveSpectateMode()
        assert(not C_SpectatingUI.IsSpectating())
        assert(C_SpectatingUI.GetSpectateTargetInfo().targetName == "")
        "#,
    )
    .unwrap();
}

#[test]
fn spectating_starts_only_under_its_game_rule() {
    let env = env_with_log();
    env.exec("A_Admin.SetSpectateTarget('Birch')").unwrap();
    event_log::take(&env);
    env.exec("C_SpectatingUI.StartSpectating()").unwrap();
    assert_eq!(event_log::take(&env), Vec::<String>::new());
    env.exec("A_Admin.SetGameRuleByID(Enum.GameRule.AfterDeathSpectatingUI, 1)")
        .unwrap();
    event_log::take(&env);
    env.exec("C_SpectatingUI.StartSpectating()").unwrap();
    assert_eq!(event_log::take(&env), ["SPECTATE_BEGIN"]);
}

#[test]
fn another_player_is_only_requested() {
    let env = env_with_log();
    env.exec(
        r#"
        C_SpectatingUI.SpectateChange(true)
        C_SpectatingUI.SpectateChange(false)
        for call, usage in pairs({
            [C_SpectatingUI.SpectateChange] = "Usage: C_SpectatingUI.SpectateChange(nextTarget)",
            [C_SpectatingUI.GetSpectatingPlayerSpellItemQuality] =
                "Usage: local quality = C_SpectatingUI.GetSpectatingPlayerSpellItemQuality(inventorySlot)",
        }) do
            local ok, message = pcall(call)
            assert(not ok and message:find(usage, 1, true), message)
        end
        "#,
    )
    .unwrap();
    assert_eq!(event_log::take(&env), Vec::<String>::new());
    assert_eq!(env.state().borrow().spectate.change_requests, [true, false]);
}

/// Clean-room answer 311: only the game has the namespace.
#[test]
fn the_login_screen_has_no_spectating_namespace() {
    let env = WowLuaEnv::new().unwrap();
    let present = "local secure = debug.getregistry().__secureenv
        return C_SpectatingUI ~= nil, rawget(secure, 'C_SpectatingUI') ~= nil";
    for (screen, expected) in [(ScreenKind::Login, false), (ScreenKind::Game, true)] {
        env.set_screen_mode(screen);
        let found: (bool, bool) = env.eval(present).unwrap();
        assert_eq!(found, (expected, expected), "{screen:?}");
    }
    env.exec("assert(C_SpectatingUI.IsSpectating() == false)")
        .unwrap();
}
