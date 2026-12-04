#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn replay(env: &WowLuaEnv, route: &str) {
    env.set_screen_size(1600.0, 1200.0);
    env.exec(route).unwrap();
}

prefork_full_ui_case! {
fn original_minimap_mail_senders(env: &WowLuaEnv) {
    replay(env, include_str!("fixtures/retail_visible_ui_18/mail.lua"));
}
}

prefork_full_ui_case! {
fn original_upgrade_cursor_selection(env: &WowLuaEnv) {
    replay(env, include_str!("fixtures/retail_visible_ui_18/upgrade.lua"));
}
}

prefork_full_ui_case! {
fn original_guild_split(env: &WowLuaEnv) {
    replay(env, include_str!("fixtures/retail_visible_ui_18/guild_split.lua"));
}
}

prefork_full_ui_case! {
fn original_guild_permissions(env: &WowLuaEnv) {
    replay(env, include_str!("fixtures/retail_visible_ui_18/guild_permissions.lua"));
}
}

prefork_full_ui_case! {
fn original_tracked_recipe_reopens(env: &WowLuaEnv) {
    replay(env, include_str!("fixtures/retail_visible_ui_18/recipe.lua"));
}
}

prefork_full_ui_case! {
fn original_tracker_uses_quest_item(env: &WowLuaEnv) {
    replay(env, include_str!("fixtures/retail_visible_ui_18/quest_item.lua"));
}
}
