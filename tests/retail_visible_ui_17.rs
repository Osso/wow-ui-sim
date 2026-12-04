#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

prefork_full_ui_case! {
fn original_quest_session_stop(env: &WowLuaEnv) {
    env.exec(include_str!("fixtures/retail_visible_ui_17/quest_stop.lua")).unwrap();
}
}

prefork_full_ui_case! {
fn original_loadout_rename(env: &WowLuaEnv) {
    env.set_screen_size(1600.0, 1200.0);
    env.exec(concat!(include_str!("fixtures/retail_visible_ui_17/loadout_edit.lua"), include_str!("fixtures/retail_visible_ui_17/loadout_rename.lua"))).unwrap();
}
}

prefork_full_ui_case! {
fn original_loadout_delete(env: &WowLuaEnv) {
    env.set_screen_size(1600.0, 1200.0);
    env.exec(concat!(include_str!("fixtures/retail_visible_ui_17/loadout_edit.lua"), include_str!("fixtures/retail_visible_ui_17/loadout_delete.lua"))).unwrap();
}
}

prefork_full_ui_case! {
fn original_loadout_shared(env: &WowLuaEnv) {
    env.set_screen_size(1600.0, 1200.0);
    env.exec(concat!(include_str!("fixtures/retail_visible_ui_17/loadout_edit.lua"), include_str!("fixtures/retail_visible_ui_17/loadout_shared.lua"))).unwrap();
}
}

prefork_full_ui_case! {
fn original_pvp_learn(env: &WowLuaEnv) {
    env.set_screen_size(1600.0, 1200.0);
    env.exec(include_str!("fixtures/retail_visible_ui_17/pvp_learn.lua")).unwrap();
}
}
