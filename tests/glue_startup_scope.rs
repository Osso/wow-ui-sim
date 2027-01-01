//! The simulator setup of a glue start.
//! Bare-env sentinels observe simulator setup, not native addon behavior.

use wow_ui_sim::client_profile::ACTIVE;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;

#[test]
fn login_screen_does_not_request_the_character_list() {
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_mode(ScreenKind::Login);
    env.exec(
        r#"
        CharacterRefreshCount = 0
        CharacterSelectListUtil = {
            GetCharacterListUpdate = function()
                CharacterRefreshCount = CharacterRefreshCount + 1
            end,
        }
        "#,
    )
    .unwrap();
    wow_ui_sim::startup::settle_headless_startup(&env);
    assert_eq!(
        env.eval::<i64>("return CharacterRefreshCount").unwrap(),
        0,
        "no character list before the login on {ACTIVE:?}"
    );
}
