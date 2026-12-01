#![cfg(feature = "client-retail")]
use crate::common::blizzard_ui_dir;
use std::path::PathBuf;

use wow_ui_sim::loader::load_addon;
use wow_ui_sim::lua_api::WowLuaEnv;

fn bnet_toc() -> PathBuf {
    wow_ui_sim::loader::find_toc_file(&blizzard_ui_dir().join("Blizzard_BNet"))
        .expect("Blizzard_BNet TOC must resolve")
}

#[test]
fn bnet_toast_global_strings_exist() {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    let strings_present: bool = env
        .eval(
            "return type(BN_TOAST_NEW_INVITE) == 'string' \
             and type(BN_TOAST_PENDING_INVITES) == 'string' \
             and type(BN_TOAST_ONLINE) == 'string' \
             and type(BN_TOAST_OFFLINE) == 'string' \
             and type(BN_TOAST_NEW_CLUB_INVITATION) == 'string' \
             and type(TIME_PLAYED_ALERT) == 'string'",
        )
        .expect("global strings probe should succeed");
    assert!(
        strings_present,
        "BN_TOAST_* and TIME_PLAYED_ALERT global strings should be defined"
    );
}

prefork_full_ui_case! {
fn blizzard_bnet_loads_without_errors(env: &WowLuaEnv) {

    {
        let mut state = env.state().borrow_mut();
        state.lua_errors.clear();
        state.lua_error_records.clear();
        state.lua_error_counts.clear();
    }

    load_addon(&env.loader_env(), &bnet_toc()).expect("Blizzard_BNet should load via Rust loader");

    let load_errors: Vec<String> = env.state().borrow().lua_errors.clone();
    assert!(
        load_errors.is_empty(),
        "Blizzard_BNet emitted Lua errors during load:\n  {}",
        load_errors.join("\n  ")
    );

    let frames_present: bool = env
        .eval(
            "return BNToastFrame ~= nil \
             and TimeAlertFrame ~= nil \
             and type(BNToastMixin) == 'table' \
             and type(BNetTimeAlertMixin) == 'table' \
             and type(BNet_GetClientAtlas) == 'function' \
             and type(BNet_GetClientEmbeddedAtlas) == 'function' \
             and type(BNet_GetBattlenetClientAtlas) == 'function' \
             and type(BNet_GetClientEmbeddedTexture) == 'function'",
        )
        .expect("frame/mixin query should succeed");
    assert!(
        frames_present,
        "BNet frames, mixins, and helper globals should be defined after load"
    );
}
}

prefork_full_ui_case! {
fn bnet_toast_show_and_hide_run_without_errors(env: &WowLuaEnv) {

    load_addon(&env.loader_env(), &bnet_toc()).expect("Blizzard_BNet should load");

    {
        let mut state = env.state().borrow_mut();
        state.lua_errors.clear();
        state.lua_error_records.clear();
        state.lua_error_counts.clear();
    }

    env.exec("BNToastFrame:Show(); BNToastFrame:Hide()")
        .expect("Show/Hide should run");

    let errors: Vec<String> = env.state().borrow().lua_errors.clone();
    assert!(
        errors.is_empty(),
        "BNToastFrame Show/Hide emitted Lua errors:\n  {}",
        errors.join("\n  ")
    );
}
}
