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

prefork_full_ui_case! {
fn original_scoreboard_sort(env: &WowLuaEnv) {
    env.set_screen_size(1600.0, 1200.0);
    env.exec(include_str!("fixtures/retail_visible_ui_17/scoreboard_sort.lua")).unwrap();
}
}

prefork_full_ui_case! {
fn original_languages(env: &WowLuaEnv) {
    env.set_screen_size(1600.0, 1200.0);
    env.exec(include_str!("fixtures/retail_visible_ui_17/languages.lua")).unwrap();
}
}

prefork_full_ui_case! {
fn original_roll(env: &WowLuaEnv) {
    env.set_screen_size(1600.0, 1200.0);
    env.exec(include_str!("fixtures/retail_visible_ui_17/roll.lua")).unwrap();
}
}

prefork_full_ui_case! {
fn original_channel_list(env: &WowLuaEnv) {
    env.set_screen_size(1600.0, 1200.0);
    env.exec(include_str!("fixtures/retail_visible_ui_17/channel_list.lua")).unwrap();
}
}

prefork_full_ui_case! {
fn original_registrar(env: &WowLuaEnv) {
    env.set_screen_size(1600.0, 1200.0);
    env.exec(include_str!("fixtures/retail_visible_ui_17/registrar.lua")).unwrap();
}
}

prefork_full_ui_case! {
fn original_registrar_purchase(env: &WowLuaEnv) {
    env.set_screen_size(1600.0, 1200.0);
    env.exec(include_str!("fixtures/forever_visible_ui_16_shared/registrar.lua")).unwrap();
    assert_eq!(env.state().borrow().world.guild_charter_name.as_deref(), Some("Audit Guild"));
}
}
