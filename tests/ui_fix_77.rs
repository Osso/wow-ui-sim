#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn replay(env: &WowLuaEnv, input: &str, script: &str) {
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    let common = include_str!("fixtures/ui_fix_77/common.lua");
    env.exec(&[input, common, script].join("\n")).unwrap();
}

fn quest(env: &WowLuaEnv, inputs: &str) {
    replay(env, inputs, include_str!("fixtures/ui_fix_77/quest.lua"));
}

fn action(env: &WowLuaEnv, inputs: &str) {
    replay(env, inputs, include_str!("fixtures/ui_fix_77/action.lua"));
}

prefork_full_ui_case! {
fn tracker_hearthstone_icon(env: &WowLuaEnv) {
    quest(env, "local id,icon,name,output=6948,134414,'Hearthstone','icon'");
}
}

prefork_full_ui_case! {
fn tracker_hearthstone_link(env: &WowLuaEnv) {
    quest(env, "local id,icon,name,output=6948,134414,'Hearthstone','link'");
}
}

prefork_full_ui_case! {
fn tracker_garrison_hearthstone_icon(env: &WowLuaEnv) {
    quest(env, "local id,icon,name,output=110560,1041860,'Garrison Hearthstone','icon'");
}
}

prefork_full_ui_case! {
fn tracker_garrison_hearthstone_link(env: &WowLuaEnv) {
    quest(env, "local id,icon,name,output=110560,1041860,'Garrison Hearthstone','link'");
}
}

prefork_full_ui_case! {
fn action_potion_count(env: &WowLuaEnv) {
    action(env, "local id,count,duration,output=58487,7,37,'count'");
}
}

prefork_full_ui_case! {
fn action_potion_cooldown(env: &WowLuaEnv) {
    action(env, "local id,count,duration,output=58487,7,37,'cooldown'");
}
}

prefork_full_ui_case! {
fn action_scroll_count(env: &WowLuaEnv) {
    action(env, "local id,count,duration,output=37118,13,59,'count'");
}
}

prefork_full_ui_case! {
fn action_scroll_cooldown(env: &WowLuaEnv) {
    action(env, "local id,count,duration,output=37118,13,59,'cooldown'");
}
}
