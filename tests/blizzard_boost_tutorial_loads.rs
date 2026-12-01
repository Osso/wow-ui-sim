#![cfg(feature = "client-retail")]
use crate::common::blizzard_ui_dir;
use std::path::PathBuf;

use wow_ui_sim::loader::load_addon;
use wow_ui_sim::lua_api::WowLuaEnv;

fn dispatcher_toc() -> PathBuf {
    blizzard_ui_dir().join("Blizzard_Dispatcher/Blizzard_Dispatcher.toc")
}

fn boost_tutorial_toc() -> PathBuf {
    blizzard_ui_dir().join("Blizzard_BoostTutorial/Blizzard_BoostTutorial.toc")
}

#[test]
fn boost_tutorial_required_globals_exist() {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    let present: bool = env
        .eval(
            "return type(GetActionInfo) == 'function' \
             and type(GetTime) == 'function' \
             and type(PickupAction) == 'function' \
             and type(ClearCursor) == 'function' \
             and type(GetNumShapeshiftForms) == 'function' \
             and type(GetShapeshiftFormInfo) == 'function'",
        )
        .expect("globals probe should succeed");
    assert!(
        present,
        "BoostTutorial action/spell/shapeshift globals should be defined"
    );
}

prefork_full_ui_case! {
fn blizzard_boost_tutorial_loads_without_errors(env: &WowLuaEnv) {

    load_addon(&env.loader_env(), &dispatcher_toc()).expect("Blizzard_Dispatcher should load");

    {
        let mut state = env.state().borrow_mut();
        state.lua_errors.clear();
        state.lua_error_records.clear();
        state.lua_error_counts.clear();
    }

    load_addon(&env.loader_env(), &boost_tutorial_toc())
        .expect("Blizzard_BoostTutorial should load via Rust loader");

    let load_errors: Vec<String> = env.state().borrow().lua_errors.clone();
    assert!(
        load_errors.is_empty(),
        "Blizzard_BoostTutorial emitted Lua errors during load:\n  {}",
        load_errors.join("\n  ")
    );

    let frames_present: bool = env
        .eval(
            "return type(BoostTutorial) == 'table' \
             and type(BoostTutorial.HighlightSpell) == 'function' \
             and type(BoostTutorial.UnhighlightSpells) == 'function' \
             and type(BoostTutorial.OnEvent) == 'function' \
             and type(BoostTutorial.Init) == 'function' \
             and type(NPE_TutorialPointerFrame) == 'table' \
             and type(NPE_TutorialPointerFrame.Show) == 'function' \
             and type(NPE_TutorialPointerFrame.Hide) == 'function' \
             and NPE_TutorialKeyboardMouseFrame_Frame ~= nil \
             and NPE_TutorialMainFrame_Frame ~= nil \
             and NPE_TutorialInterfaceHelp ~= nil",
        )
        .expect("frame/mixin query should succeed");
    assert!(
        frames_present,
        "BoostTutorial frames and mixin globals should be defined after load"
    );
}
}

prefork_full_ui_case! {
fn boost_tutorial_unhighlight_runs_without_errors(env: &WowLuaEnv) {

    load_addon(&env.loader_env(), &dispatcher_toc()).expect("Blizzard_Dispatcher should load");
    load_addon(&env.loader_env(), &boost_tutorial_toc())
        .expect("Blizzard_BoostTutorial should load");

    {
        let mut state = env.state().borrow_mut();
        state.lua_errors.clear();
        state.lua_error_records.clear();
        state.lua_error_counts.clear();
    }

    env.exec("BoostTutorial:UnhighlightSpells()")
        .expect("UnhighlightSpells should run");

    let errors: Vec<String> = env.state().borrow().lua_errors.clone();
    assert!(
        errors.is_empty(),
        "BoostTutorial:UnhighlightSpells emitted Lua errors:\n  {}",
        errors.join("\n  ")
    );
}
}
