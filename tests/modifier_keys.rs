//! Modifier-key probes — SimState-backed round-trip.

use std::path::PathBuf;

use wow_ui_sim::lua_api::WowLuaEnv;

fn source_path(relative_path: &str) -> PathBuf {
    PathBuf::from(env!("WOW_UI_SIM_TEST_SOURCE_ROOT")).join(relative_path)
}

fn all(env: &WowLuaEnv) -> (bool, bool, bool, bool, bool) {
    env.eval(
        r#"
        return IsShiftKeyDown(), IsControlKeyDown(), IsAltKeyDown(),
               IsMetaKeyDown(), IsModifierKeyDown()
        "#,
    )
    .unwrap()
}

#[test]
fn modifier_keys_live_under_real_globals_boundary() {
    assert!(
        !source_path("src/lua_api/globals/modifier_keys.rs").exists()
            && !source_path("crates").read_dir().unwrap().any(|dir| dir
                .unwrap()
                .path()
                .join("src/lua_api/globals/modifier_keys.rs")
                .exists()),
        "modifier-key globals are modeled through SimState and belong under globals::real",
    );
    assert!(
        source_path("crates/sim-system/src/lua_api/globals/real/modifier_keys.rs").exists(),
        "modifier-key globals should stay classified as real modeled Lua globals",
    );
}

#[test]
fn defaults_all_false() {
    let env = WowLuaEnv::new().unwrap();
    let (shift, ctrl, alt, meta, any) = all(&env);
    assert!(!shift);
    assert!(!ctrl);
    assert!(!alt);
    assert!(!meta);
    assert!(!any);
}

#[test]
fn set_shift_flips_shift_and_any_modifier() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("A_Admin.SetShiftKeyDown(true)").unwrap();
    let (shift, _, _, _, any) = all(&env);
    assert!(shift);
    assert!(
        any,
        "IsModifierKeyDown should report true when shift is held"
    );
}

#[test]
fn set_control_contributes_to_any_modifier() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("A_Admin.SetControlKeyDown(true)").unwrap();
    let (_, ctrl, _, _, any) = all(&env);
    assert!(ctrl);
    assert!(any);
}

#[test]
fn set_alt_contributes_to_any_modifier() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("A_Admin.SetAltKeyDown(true)").unwrap();
    let (_, _, alt, _, any) = all(&env);
    assert!(alt);
    assert!(any);
}

#[test]
fn meta_does_not_contribute_to_any_modifier() {
    // Real WoW: IsModifierKeyDown is shift || control || alt, NOT meta.
    let env = WowLuaEnv::new().unwrap();
    env.exec("A_Admin.SetMetaKeyDown(true)").unwrap();
    let (_, _, _, meta, any) = all(&env);
    assert!(meta);
    assert!(
        !any,
        "IsModifierKeyDown should NOT include meta — matches WoW semantics",
    );
}

#[test]
fn no_arg_defaults_to_true_for_all_setters() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("A_Admin.SetShiftKeyDown()").unwrap();
    env.exec("A_Admin.SetControlKeyDown()").unwrap();
    env.exec("A_Admin.SetAltKeyDown()").unwrap();
    env.exec("A_Admin.SetMetaKeyDown()").unwrap();
    let (shift, ctrl, alt, meta, any) = all(&env);
    assert!(shift);
    assert!(ctrl);
    assert!(alt);
    assert!(meta);
    assert!(any);
}

#[test]
fn setters_can_release_keys() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("A_Admin.SetShiftKeyDown(true)").unwrap();
    env.exec("A_Admin.SetShiftKeyDown(false)").unwrap();
    let (shift, _, _, _, any) = all(&env);
    assert!(!shift);
    assert!(!any);
}

#[test]
fn multiple_modifiers_set_simultaneously() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("A_Admin.SetShiftKeyDown(true)").unwrap();
    env.exec("A_Admin.SetAltKeyDown(true)").unwrap();
    let (shift, ctrl, alt, _, any) = all(&env);
    assert!(shift);
    assert!(!ctrl);
    assert!(alt);
    assert!(any);
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn selected_controls_setting_reads_two_modified_click_bindings() {
    let env = selected_game_ui::load_selected_game_ui(
        "",
        &[
            "Blizzard_SettingsDefinitions_Frame",
            "Blizzard_Settings_Shared",
        ],
    );
    env.exec(
        r#"
        local setting = Settings.GetSetting('AUTOLOOTTOGGLE')
        assert(setting and setting:GetValue() == 'SHIFT')
        SetModifiedClick('AUTOLOOTTOGGLE', 'CTRL')
        assert(setting:GetValue() == 'CTRL')
        SetModifiedClick('AUTOLOOTTOGGLE', 'ALT')
        assert(setting:GetValue() == 'ALT')
        A_Admin.SetAltKeyDown(true)
        assert(IsModifiedClick('AUTOLOOTTOGGLE'))
    "#,
    )
    .expect("selected Controls setting must read the supplied bindings");
}

#[test]
fn modified_click_queries_use_replacement_state() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("SetModifiedClick('CHATLINK', 'CTRL')").unwrap();
    let before: String = env.eval("return GetModifiedClick('CHATLINK')").unwrap();
    assert_eq!(before, "CTRL");
    env.exec("SetModifiedClick('CHATLINK', 'ALT')").unwrap();
    let after: String = env.eval("return GetModifiedClick('CHATLINK')").unwrap();
    assert_eq!(after, "ALT");
}

/// The stock bindings file of PTR and Forever has `EXPANDTOOLTIP`; only the one of Wrath has
/// `SOCKETITEM`, and it has no `EXPANDITEM`.
#[test]
fn an_action_has_a_binding_only_on_the_clients_that_define_it() {
    let env = WowLuaEnv::new().unwrap();
    let wrath = cfg!(feature = "client-wrath");
    let expand_tooltip = cfg!(any(feature = "client-ptr", feature = "client-wowforever"));
    for (action, stock, defined) in [
        ("EXPANDTOOLTIP", "SHIFT", expand_tooltip),
        ("EXPANDITEM", "SHIFT-BUTTON2", !wrath),
        ("SOCKETITEM", "SHIFT-BUTTON2", wrath),
    ] {
        let binding: Option<String> = env
            .eval(&format!("return GetModifiedClick('{action}')"))
            .unwrap();
        let unknown = (!cfg!(feature = "retail-12-1-5")).then_some("NONE");
        let expected = if defined { Some(stock) } else { unknown };
        assert_eq!(binding.as_deref(), expected, "{action}");
    }
}

/// Clean room answer 540, 4.
#[test]
fn is_modified_click_needs_the_key_of_the_named_action() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
            SetModifiedClick('SELFCAST', 'ALT')
            A_Admin.SetShiftKeyDown(true)
            assert(not IsModifiedClick('SELFCAST'), 'another key')
            assert(IsModifiedClick(), 'any key without a name')
            A_Admin.SetAltKeyDown(true)
            assert(IsModifiedClick('SELFCAST'))
            "#,
        )
        .unwrap();
}

#[test]
fn is_modified_click_follows_any_non_meta_modifier() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("SetModifiedClick('CHATLINK', 'SHIFT')").unwrap();

    let before: bool = env.eval("return IsModifiedClick('CHATLINK')").unwrap();
    assert!(
        !before,
        "IsModifiedClick should start false when no modifiers are held"
    );

    env.exec("A_Admin.SetShiftKeyDown(true)").unwrap();
    let during: bool = env.eval("return IsModifiedClick('CHATLINK')").unwrap();
    assert!(
        during,
        "IsModifiedClick should report true when a non-meta modifier is held"
    );

    env.exec("A_Admin.SetShiftKeyDown(false)").unwrap();
    env.exec("A_Admin.SetMetaKeyDown(true)").unwrap();
    let meta_only: bool = env.eval("return IsModifiedClick('CHATLINK')").unwrap();
    assert!(
        !meta_only,
        "IsModifiedClick should mirror IsModifierKeyDown semantics and ignore meta-only input"
    );
}

#[test]
fn modified_click_setter_validates_catalog_and_returns_no_values() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(GetModifiedClick('CHATLINK') == 'SHIFT-BUTTON1')
        assert(GetModifiedClick('SELFCAST') == 'ALT')
        assert(select('#', SetModifiedClick('CHATLINK', 'CTRL')) == 0)
        assert(select('#', SetModifiedClick('SELFCAST', 'SHIFT')) == 0)
        assert(GetModifiedClick('CHATLINK') == 'CTRL')
        assert(GetModifiedClick('SELFCAST') == 'SHIFT')
        assert(not pcall(SetModifiedClick, 'UNKNOWN_ACTION', 'ALT'))
        assert(not pcall(SetModifiedClick, 123456, 'SHIFT'))
        assert(GetModifiedClick('CHATLINK') == 'CTRL')
        assert(GetModifiedClick('SELFCAST') == 'SHIFT')
    "#,
    )
    .unwrap();
}
