//! The preferred language and data center of the account (docs/specs/account-preferred-play.md).
#![cfg(modern_retail_api)]

use crate::common::event_log;
use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn a_reply_fills_the_settings_and_a_failed_one_keeps_the_success() {
    let env = WowLuaEnv::new().unwrap();
    event_log::install(&env);
    env.exec(
        r##"
        function settings()
            assert(select("#", C_AccountServices.GetPreferredPlaySettings()) == 6)
            return table.concat({ tostringall(C_AccountServices.GetPreferredPlaySettings()) }, ",")
        end
        function tostringall(...)
            local texts = { ... }
            for index, value in ipairs(texts) do texts[index] = tostring(value) end
            return unpack(texts)
        end
        assert(settings() == "false,0,0,0,0,0", settings())
        A_Admin.ReceivePreferredPlaySettings(true, 3, 7, 1000, 2000, 30)
        assert(settings() == "true,3,7,1000,2000,30", settings())
        A_Admin.ReceivePreferredPlaySettings(false, 0, 0, 0, 0, 0)
        assert(settings() == "true,0,0,0,0,0", settings())
        "##,
    )
    .unwrap();
    assert_eq!(
        event_log::take(&env),
        [
            "PREFERRED_PLAY_SETTINGS_UPDATED|true|3|7|1000|2000",
            "PREFERRED_PLAY_SETTINGS_UPDATED|false|0|0|0|0",
        ]
    );
}

#[test]
fn a_change_is_sent_only_by_a_ready_client() {
    let env = WowLuaEnv::new().unwrap();
    event_log::install(&env);
    env.exec(
        r#"
        assert(C_AccountServices.RequestPreferredPlaySettings() == false)
        assert(C_AccountServices.SetPreferredPlaySettings(3, 0) == false)
        A_Admin.SetPreferredPlayReady(true)
        assert(C_AccountServices.RequestPreferredPlaySettings() == true)
        assert(C_AccountServices.SetPreferredPlaySettings(3.9) == true)
        assert(C_AccountServices.SetPreferredPlaySettings(nil, "7") == true)
        assert(C_AccountServices.GetPreferredPlaySettings() == false)
        local ok, message = pcall(C_AccountServices.SetPreferredPlaySettings, -1)
        assert(not ok and message:find("outside of expected range 0 to 4294967295", 1, true), message)
        assert(message:find("C_AccountServices.SetPreferredPlaySettings([preferredLocaleID", 1, true), message)
        "#,
    )
    .unwrap();
    assert_eq!(event_log::take(&env), Vec::<String>::new());
    let state = env.state().borrow();
    assert_eq!(state.account_preferred_play.sent_changes, [(3, 0), (0, 7)]);
}

#[test]
fn only_forever_selects_no_realm() {
    let env = WowLuaEnv::new().unwrap();
    let realmless: bool = env
        .eval("return C_CharacterServices.IsRealmlessRealmSelectionEnabled()")
        .unwrap();
    assert_eq!(realmless, ACTIVE == ClientProfile::WowForever);
}

/// `Blizzard_Settings_PreferredPlaySettings.lua:216` registers the event.
#[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
#[test]
fn the_settings_event_can_be_registered() {
    WowLuaEnv::new()
        .unwrap()
        .exec("CreateFrame('Frame'):RegisterEvent('PREFERRED_PLAY_SETTINGS_UPDATED')")
        .unwrap();
}
