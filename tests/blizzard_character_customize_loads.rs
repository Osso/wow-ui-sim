#![cfg(feature = "client-retail")]
use crate::common::blizzard_ui_dir;
use std::path::PathBuf;

use wow_ui_sim::loader::load_addon;
use wow_ui_sim::lua_api::WowLuaEnv;

fn character_customize_toc() -> PathBuf {
    blizzard_ui_dir().join("Blizzard_CharacterCustomize/Blizzard_CharacterCustomize.toc")
}

prefork_full_ui_case! {
fn blizzard_character_customize_loads_without_errors(env: &WowLuaEnv) {

    {
        let mut state = env.state().borrow_mut();
        state.lua_errors.clear();
        state.lua_error_records.clear();
        state.lua_error_counts.clear();
    }

    load_addon(&env.loader_env(), &character_customize_toc())
        .expect("Blizzard_CharacterCustomize should load via Rust loader");

    let load_errors: Vec<String> = env.state().borrow().lua_errors.clone();
    assert!(
        load_errors.is_empty(),
        "Blizzard_CharacterCustomize emitted Lua errors during load:\n  {}",
        load_errors.join("\n  ")
    );

    let frame_present: bool = env
        .eval("return CharCustomizeFrame ~= nil")
        .expect("CharCustomizeFrame query should succeed");
    assert!(
        frame_present,
        "CharCustomizeFrame should be defined after load"
    );

    let mixins_present: bool = env
        .eval(
            "return type(CharCustomizeMixin) == 'table' \
                and type(CharCustomizeParentFrameBaseMixin) == 'table' \
                and type(CharCustomizeCategoryButtonMixin) == 'table' \
                and type(CharCustomizeShapeshiftFormButtonMixin) == 'table' \
                and type(CharCustomizeRidingDrakeButtonMixin) == 'table' \
                and type(CharCustomizeAlteredFormButtonMixin) == 'table' \
                and type(CharCustomizeBodyTypeButtonMixin) == 'table'",
        )
        .expect("mixin query should succeed");
    assert!(
        mixins_present,
        "Blizzard_CharacterCustomize mixin tables should be defined after load"
    );
}
}

prefork_full_ui_case! {
fn char_customize_frame_show_and_hide_run_without_errors(env: &WowLuaEnv) {

    load_addon(&env.loader_env(), &character_customize_toc())
        .expect("Blizzard_CharacterCustomize should load");

    {
        let mut state = env.state().borrow_mut();
        state.lua_errors.clear();
        state.lua_error_records.clear();
        state.lua_error_counts.clear();
    }

    env.exec("CharCustomizeFrame:Show(); CharCustomizeFrame:Hide()")
        .expect("CharCustomizeFrame Show/Hide should run");

    let unexpected_errors: Vec<String> = env.state().borrow().lua_errors.clone();
    assert!(
        unexpected_errors.is_empty(),
        "CharCustomizeFrame Show/Hide emitted Lua errors:\n  {}",
        unexpected_errors.join("\n  ")
    );
}
}
