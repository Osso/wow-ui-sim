//! W11: the offline kiosk returns no values, not a single false value.
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn offline_kiosk_methods_return_no_values() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(type(Kiosk) == 'table' and C_Kiosk == nil)
        assert(type(Kiosk.GetKioskLoginInfo) == 'function')
        assert(Kiosk.IsEnabled() == false and select('#', Kiosk.IsEnabled()) == 1)
        assert(Kiosk.IsCompetitiveModeEnabled() == false and select('#', Kiosk.IsCompetitiveModeEnabled()) == 1)
        for _, key in ipairs({'StartSession', 'IsExpired', 'IsInLobby', 'ShutdownSession'}) do
            assert(type(Kiosk[key]) == 'function', key)
            assert(select('#', Kiosk[key](120)) == 0, key)
        end
    "#,
    )
    .unwrap();
}

/// VERIFIED (wowless captures): Retail 12.1.5 does not have the enum.
#[test]
fn the_experience_enum_follows_the_client() {
    let env = WowLuaEnv::new().unwrap();
    if cfg!(ptr_forever_api) {
        env.exec("assert(Enum.KioskExperience.One == 0 and Enum.KioskExperience.Two == 1)")
    } else {
        env.exec("assert(Enum.KioskExperience == nil)")
    }
    .unwrap();
}

#[test]
fn housing_and_god_mode_are_functions_of_the_modern_clients() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(&format!(
        r#"
        for _, key in ipairs({{'EnableGodMode', 'RequestHousingReset', 'IsHousingResetPending'}}) do
            assert((Kiosk[key] ~= nil) == {}, key)
            if Kiosk[key] then assert(select('#', Kiosk[key]()) == 0, key) end
        end
        "#,
        cfg!(modern_retail_api)
    ))
    .unwrap();
}

#[test]
fn enabled_session_reports_supplied_state() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.SetKioskSession({enabled = true, competitive = false})
        assert(Kiosk.IsEnabled() == true and select('#', Kiosk.IsEnabled()) == 1)
        assert(Kiosk.IsCompetitiveModeEnabled() == false
            and select('#', Kiosk.IsCompetitiveModeEnabled()) == 1)
        "#,
    )
    .unwrap();
}

#[cfg(ptr_forever_api)]
const ACTIVE_BRANCH_SCRIPT: &str = r#"
        A_Admin.SetManualClock(0)
        A_Admin.SetKioskSession({enabled = true, competitive = false})
        assert(Kiosk.IsEnabled() == true)
        assert(Kiosk.IsCompetitiveModeEnabled() == false)
        assert(select('#', Kiosk.IsExpired()) == 1 and Kiosk.IsExpired() == false)
        assert(select('#', Kiosk.IsInLobby()) == 1 and Kiosk.IsInLobby() == true)
        assert(select('#', Kiosk.IsHousingResetPending()) == 1)
        assert(type(Kiosk.IsHousingResetPending()) == 'boolean')
        assert(select('#', Kiosk.StartSession(400)) == 0)
        assert(Kiosk.IsInLobby() == false)
        assert(Kiosk.IsExpired() == false)
        assert(Kiosk.IsEnabled() == true)
        assert(Kiosk.GetSecondsRemaining() == 400)
        A_Admin.AdvanceTime(100)
        assert(Kiosk.GetSecondsRemaining() == 300)
        assert(select('#', Kiosk.RequestHousingReset()) == 0)
        assert(select('#', Kiosk.ShutdownSession()) == 0)
        assert(Kiosk.IsInLobby() == true)
        assert(Kiosk.IsExpired() == false)
        assert(Kiosk.IsEnabled() == true)
        assert(Kiosk.GetSecondsRemaining() == 0)
        assert(select('#', Kiosk.StartSession(50)) == 0)
        assert(Kiosk.GetSecondsRemaining() == 50)
        A_Admin.AdvanceTime(60)
        assert(Kiosk.GetSecondsRemaining() == 0)
"#;

#[test]
fn enabled_session_runs_verified_active_branch() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.SetKioskSession({enabled = true, competitive = false})
        assert(Kiosk.IsEnabled() == true)
        assert(Kiosk.IsCompetitiveModeEnabled() == false)
        "#,
    )
    .unwrap();
    #[cfg(ptr_forever_api)]
    env.exec(ACTIVE_BRANCH_SCRIPT).unwrap();
}

#[cfg(ptr_forever_api)]
#[test]
fn explicit_kiosk_session_is_independent_of_event_activity() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(select('#', Kiosk.IsSessionActive()) == 0)
        for _, active in ipairs({false, true}) do
            A_Admin.SetBlizzCon2026Session(false, Enum.Bc26Experience.Skyborne, true, active)
            assert(Kiosk.IsSessionActive() == active)
        end
    "#,
    )
    .unwrap();
}

#[test]
fn kiosk_experience_methods_follow_product() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(if cfg!(not(ptr_forever_api)) {
        "Forever = false"
    } else {
        "Forever = true"
    })
    .unwrap();
    env.exec(
        r#"
        if Forever then
            assert(Kiosk.GetCharacterTemplateSetIndex == nil)
        else
            assert(select('#', Kiosk.GetCharacterTemplateSetIndex()) == 0)
        end
        for _, key in ipairs({'GetCharacterTemplateSetID', 'GetSessionDuration',
                'GetSecondsRemaining', 'IsSessionTimed', 'IsSessionActive',
                'ShouldDeleteAllCharacters'}) do
            if Forever then
                assert(select('#', Kiosk[key](0)) == 0, key)
            else
                assert(Kiosk[key] == nil, key)
            end
        end
    "#,
    )
    .unwrap();
}
