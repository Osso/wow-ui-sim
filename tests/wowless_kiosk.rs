//! W11: the offline kiosk returns no values, not a single false value.
#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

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
        for _, key in ipairs({'StartSession', 'IsExpired', 'EnableGodMode',
                'IsInLobby', 'RequestHousingReset', 'IsHousingResetPending',
                'ShutdownSession'}) do
            assert(type(Kiosk[key]) == 'function', key)
            assert(select('#', Kiosk[key](120)) == 0, key)
        end
    "#,
    )
    .unwrap();
}

#[test]
fn enabled_session_is_not_cleared_by_gated_calls() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.SetKioskSession({enabled = true, competitive = false})
        assert(Kiosk.IsEnabled())
        assert(select('#', Kiosk.StartSession(120)) == 0)
        assert(select('#', Kiosk.ShutdownSession()) == 0)
        assert(Kiosk.IsEnabled(), 'unmodeled active calls must not clear supplied state')
        "#,
    )
    .unwrap();
}

#[cfg(feature = "client-wowforever")]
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
    env.exec(if cfg!(feature = "client-retail") {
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
