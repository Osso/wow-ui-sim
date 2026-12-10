#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

const CLOCK: &str = include_str!("fixtures/ui_fix_65/common.lua");
const BACKPACK: &str = include_str!("fixtures/ui_fix_67/backpack.lua");
const OWNED: &str = include_str!("fixtures/ui_fix_70/owned.lua");
const HOVER: &str = include_str!("fixtures/ui_fix_71/hover.lua");
const COMPARE: &str = include_str!("fixtures/ui_fix_71/compare.lua");
const MAIL: &str = include_str!("fixtures/ui_fix_71/mail.lua");
const ACTION: &str = include_str!("fixtures/ui_fix_71/action.lua");
const MACRO: &str = include_str!("fixtures/ui_fix_71/macro.lua");

fn replay(env: &WowLuaEnv, input: &str, setup: &str, script: &str) {
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env.exec(&[input, CLOCK, BACKPACK, HOVER, setup, script].join("\n"))
        .unwrap();
}

prefork_full_ui_case! {
fn equipped_level_221125(env: &WowLuaEnv) {
    replay(env, "local item, other, kind, increase, gem, check = 221125, 211993, 'Red', 4, 1, 'equipped'", OWNED, COMPARE);
}
}

prefork_full_ui_case! {
fn comparison_level_221125(env: &WowLuaEnv) {
    replay(env, "local item, other, kind, increase, gem, check = 221125, 211993, 'Red', 4, 1, 'comparison'", OWNED, COMPARE);
}
}

prefork_full_ui_case! {
fn equipped_level_211993(env: &WowLuaEnv) {
    replay(env, "local item, other, kind, increase, gem, check = 211993, 221125, 'Red', 4, 1, 'equipped'", OWNED, COMPARE);
}
}

prefork_full_ui_case! {
fn comparison_level_211993(env: &WowLuaEnv) {
    replay(env, "local item, other, kind, increase, gem, check = 211993, 221125, 'Red', 4, 1, 'comparison'", OWNED, COMPARE);
}
}

prefork_full_ui_case! {
fn send_mail_level_1728(env: &WowLuaEnv) {
    replay(env, "local item, kind, increase, gem = 1728, 'Red', 4, 1", OWNED, MAIL);
}
}

prefork_full_ui_case! {
fn send_mail_level_221125(env: &WowLuaEnv) {
    replay(env, "local item, kind, increase, gem = 221125, 'Red', 4, 1", OWNED, MAIL);
}
}

prefork_full_ui_case! {
fn bag_item_action_6948(env: &WowLuaEnv) {
    replay(env, "local item = 6948", "", ACTION);
}
}

prefork_full_ui_case! {
fn bag_item_action_1728(env: &WowLuaEnv) {
    replay(env, "local item = 1728", "", ACTION);
}
}

prefork_full_ui_case! {
fn macro_item_tooltip_1728(env: &WowLuaEnv) {
    replay(env, "local item = 1728", "", MACRO);
}
}

prefork_full_ui_case! {
fn macro_item_tooltip_221125(env: &WowLuaEnv) {
    replay(env, "local item = 221125", "", MACRO);
}
}

prefork_full_ui_case! {
fn comparison_upgraded_one_hand_teebu(env: &WowLuaEnv) {
    replay(env, "local item, other, kind, increase, gem = 1728, 251100, 'Red', 4, 1", OWNED, include_str!("fixtures/keep_models_76/compare_weapon.lua"));
}
}

prefork_full_ui_case! {
fn comparison_upgraded_one_hand_mallet(env: &WowLuaEnv) {
    replay(env, "local item, other, kind, increase, gem = 251100, 1728, 'Red', 7, 1", OWNED, include_str!("fixtures/keep_models_76/compare_weapon.lua"));
}
}
