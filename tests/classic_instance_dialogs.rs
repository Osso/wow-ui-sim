//! The instance dialogs of Mists, Era, Anniversary and Wrath count down and send the answer of
//! the player.
#![cfg(any(classic_client_api, feature = "client-wrath"))]

use crate::classic_bags_bank::classic_env;
use crate::common::panel_fixtures::recorded_lua_errors;
use wow_ui_sim::lua_api::WowLuaEnv;

fn run(env: &WowLuaEnv, lua: &str) {
    env.exec(lua)
        .unwrap_or_else(|error| panic!("{lua}\n{error}"));
    assert_eq!(recorded_lua_errors(env), Vec::<String>::new());
}

#[test]
fn the_lock_dialog_shows_the_bosses_and_sends_each_answer() {
    let env = classic_env();
    env.exec("A_Admin.SetManualClock(100)").unwrap();
    for (button, accepted) in [(1, true), (2, false)] {
        run(
            &env,
            &format!(
                r#"
                A_Admin.SetInstanceLock(300, false, true,
                    {{{{name = "Ragnaros", killed = true}}, {{name = "Golemagg"}}}})
                local dialog = assert(StaticPopup_FindVisible("INSTANCE_LOCK"), "lock dialog")
                A_Admin.AdvanceTime(1)
                local text = _G[dialog:GetName() .. "Text"]:GetText()
                assert(text:find(BOSSES_KILLED:format(1, 2), 1, true), text)
                _G[dialog:GetName() .. "Button{button}"]:Click()
                assert(not StaticPopup_FindVisible("INSTANCE_LOCK"))
                assert(GetInstanceLockTimeRemaining() == 0, "one answer ends the question")
                "#
            ),
        );
        let answer = env
            .state()
            .borrow()
            .interaction_dialogs
            .timers
            .instance_lock_response;
        assert_eq!(answer, Some(accepted));
    }
}

#[test]
fn the_boot_dialog_shows_the_time_until_the_player_must_leave() {
    let env = classic_env();
    run(
        &env,
        r#"
        A_Admin.SetManualClock(100)
        A_Admin.SetInstanceBoot(50)
        local dialog = assert(StaticPopup_FindVisible("INSTANCE_BOOT"), "boot dialog")
        A_Admin.AdvanceTime(10)
        local text = _G[dialog:GetName() .. "Text"]:GetText()
        assert(text:find("40", 1, true), text)
        A_Admin.SetInstanceBoot(nil)
        assert(not StaticPopup_FindVisible("INSTANCE_BOOT"))
        "#,
    );
}
