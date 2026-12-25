//! Classic clients start with the CVar defaults of their own native capture.
//! See `docs/specs/native-cvar-profile-defaults.md`.
#![cfg(classic_client_api)]

use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;

/// The store is empty, so a value that the host saved cannot replace a default.
fn assert_defaults(expected: &[(&str, &str)]) {
    let session = tempfile::tempdir().expect("empty CVar store");
    let env =
        WowLuaEnv::with_session_wtf_path(session.path().to_path_buf()).expect("Lua environment");
    for (name, default) in expected {
        let actual: (Option<String>, Option<String>) = env
            .eval(&format!(
                "return GetCVar('{name}'), C_CVar.GetCVarDefault('{name}')"
            ))
            .expect("read CVar");
        let wanted = Some((*default).to_string());
        assert_eq!(actual, (wanted.clone(), wanted), "{name}");
    }
}

#[test]
fn captured_defaults_replace_the_retail_values() {
    assert_defaults(&[
        ("chatStyle", "classic"),
        ("whisperMode", "inline"),
        ("lootUnderMouse", "0"),
        ("nameplateShowEnemies", "0"),
        ("worldMapOpacity", "0"),
    ]);
}

#[test]
fn cvars_that_retail_lacks_have_their_captured_default() {
    assert_defaults(&[
        ("consolidateBuffs", "0"),
        ("characterFrameCollapsed", "1"),
        ("showMinimapClock", "1"),
        ("developerLogFilterError", "1"),
    ]);
}

#[test]
fn each_client_has_its_own_values() {
    let (large_numbers, target_castbar, classic_guild) = match ACTIVE {
        ClientProfile::Mists => ("1", "1", "0"),
        _ => ("0", "0", "1"),
    };
    assert_defaults(&[
        ("breakUpLargeNumbers", large_numbers),
        ("showTargetCastbar", target_castbar),
        ("useClassicGuildUI", classic_guild),
    ]);
}

#[test]
fn simulator_choices_stay_as_on_the_other_clients() {
    assert_defaults(&[("showTutorials", "0"), ("lockActionBars", "0")]);
}

#[test]
fn cvar_info_reports_the_captured_scope() {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(
        r#"
        SetCVar('chatStyle', 'im')
        local value, default, account, character = C_CVar.GetCVarInfo('chatStyle')
        assert(value == 'im' and default == 'classic')
        assert(account == true and character == false)
        account, character = select(3, C_CVar.GetCVarInfo('worldMapOpacity'))
        assert(account == false and character == true)
        assert(select('#', C_CVar.GetCVarInfo('hideHelptips')) == 0, 'not in the capture')
        "#,
    )
    .expect("captured CVar metadata");
}
