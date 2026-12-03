#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

prefork_full_ui_case! {
fn blizzard_battlefield_map_loads_without_errors(env: &WowLuaEnv) {

    {
        let mut state = env.state().borrow_mut();
        state.lua_errors.clear();
        state.lua_error_records.clear();
        state.lua_error_counts.clear();
    }

    let (loaded, reason): (bool, Option<String>) = env
        .eval("return C_AddOns.LoadAddOn('Blizzard_BattlefieldMap')")
        .expect("LoadAddOn('Blizzard_BattlefieldMap') should return");
    assert!(
        loaded,
        "Blizzard_BattlefieldMap should load successfully: reason={reason:?}"
    );

    let load_errors: Vec<String> = env.state().borrow().lua_errors.clone();
    assert!(
        load_errors.is_empty(),
        "Blizzard_BattlefieldMap emitted Lua errors during load:\n  {}",
        load_errors.join("\n  ")
    );

    let frame_present: bool = env
        .eval("return BattlefieldMapFrame ~= nil and BattlefieldMapTab ~= nil")
        .expect("frame globals query should succeed");
    assert!(
        frame_present,
        "BattlefieldMapFrame and BattlefieldMapTab should be created by XML"
    );

    let mixin_loaded: bool = env
        .eval(
            "return type(BattlefieldMapMixin) == 'table' \
             and type(BattlefieldMapMixin.OnLoad) == 'function' \
             and type(BattlefieldMapTabMixin) == 'table'",
        )
        .expect("mixin query should succeed");
    assert!(
        mixin_loaded,
        "BattlefieldMapMixin/BattlefieldMapTabMixin should be defined"
    );
}
}

prefork_full_ui_case! {
fn battlefield_map_show_runs_without_errors(env: &WowLuaEnv) {

    let (loaded, _): (bool, Option<String>) = env
        .eval("return C_AddOns.LoadAddOn('Blizzard_BattlefieldMap')")
        .expect("LoadAddOn return");
    assert!(loaded);

    {
        let mut state = env.state().borrow_mut();
        state.lua_errors.clear();
        state.lua_error_records.clear();
        state.lua_error_counts.clear();
    }

    env.exec("BattlefieldMapFrame:Show(); BattlefieldMapFrame:Hide()")
        .expect("Show/Hide should run");

    let errors: Vec<String> = env.state().borrow().lua_errors.clone();
    assert!(
        errors.is_empty(),
        "BattlefieldMapFrame Show/Hide emitted Lua errors:\n  {}",
        errors.join("\n  ")
    );
}
}

prefork_full_ui_case! {
fn battlefield_map_options_persist_after_addon_loaded_event(env: &WowLuaEnv) {

    let (loaded, _): (bool, Option<String>) = env
        .eval("return C_AddOns.LoadAddOn('Blizzard_BattlefieldMap')")
        .expect("LoadAddOn return");
    assert!(loaded);

    let options_present: bool = env
        .eval(
            "return type(BattlefieldMapOptions) == 'table' \
             and BattlefieldMapOptions.locked == true \
             and BattlefieldMapOptions.showPlayers == true \
             and BattlefieldMapOptions.opacity == 0.7",
        )
        .expect("options query should succeed");
    assert!(
        options_present,
        "ADDON_LOADED handler should seed BattlefieldMapOptions defaults"
    );
}
}
