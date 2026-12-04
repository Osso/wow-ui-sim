#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn replay(env: &WowLuaEnv, script: &str) {
    env.set_screen_size(1600.0, 1200.0);
    env.exec(script).unwrap();
}

prefork_full_ui_case! {
fn original_guild_rank(env: &WowLuaEnv) {
    replay(env, include_str!("fixtures/retail_visible_ui_16/guild_rank.lua"));
}
}

prefork_full_ui_case! {
fn original_edit_delete(env: &WowLuaEnv) {
    replay(env, include_str!("fixtures/retail_visible_ui_16/edit_delete.lua"));
}
}

prefork_full_ui_case! {
fn original_channel_roster(env: &WowLuaEnv) {
    replay(env, include_str!("fixtures/retail_visible_ui_16/channel_roster.lua"));
}
}

prefork_full_ui_case! {
fn original_combat_filter(env: &WowLuaEnv) {
    replay(env, include_str!("fixtures/retail_visible_ui_16/combat_filter.lua"));
}
}

prefork_full_ui_case! {
fn original_channel_move(env: &WowLuaEnv) {
    replay(env, include_str!("fixtures/retail_visible_ui_16/channel_move.lua"));
}
}

prefork_full_ui_case! {
fn original_chat_defaults(env: &WowLuaEnv) {
    replay(env, include_str!("fixtures/retail_visible_ui_16/chat_defaults.lua"));
}
}

prefork_full_ui_case! {
fn original_chat_redock(env: &WowLuaEnv) {
    replay(env, include_str!("fixtures/retail_visible_ui_16/chat_redock.lua"));
}
}
