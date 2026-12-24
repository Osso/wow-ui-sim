#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn replay(env: &WowLuaEnv, inputs: &str, probe: &str) {
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    let common = include_str!("fixtures/ui_fix_65/common.lua");
    env.exec(&[inputs, common, probe].join("\n")).unwrap();
}

const MACRO: &str = include_str!("fixtures/ui_fix_66/macro.lua");
const REPAIR: &str = include_str!("fixtures/ui_fix_66/repair.lua");

prefork_full_ui_case! {
fn placed_macro_casts_flash_of_light(env: &WowLuaEnv) {
    replay(env, "local castID, tooltipID = 19750, 82326", MACRO);
}
}

prefork_full_ui_case! {
fn placed_macro_casts_holy_light(env: &WowLuaEnv) {
    replay(env, "local castID, tooltipID = 82326, 19750", MACRO);
}
}

prefork_full_ui_case! {
fn equipped_repair_pays_the_table_quote(env: &WowLuaEnv) {
    replay(env, "local wear, price, wallet = 32, 90950, 100000", REPAIR);
}
}

prefork_full_ui_case! {
fn equipped_repair_refuses_short_funds_without_pickup(env: &WowLuaEnv) {
    replay(env, "local wear, price, wallet = 67, 44138, 44137", REPAIR);
}
}

prefork_full_ui_case! {
fn equipped_repair_without_quote_does_not_pick_up(env: &WowLuaEnv) {
    // An item of another class than weapon and armor has no repair cost.
    // An override without a class keeps the listed class, so supply Trade Goods.
    let mut trade_good = wow_ui_sim::items::get_item(1728).unwrap().clone();
    trade_good.item_class = Some(7);
    env.state().borrow_mut().item_overrides.insert(1728, trade_good);
    replay(env, "local wear, price, wallet = 67, 0, 100", REPAIR);
}
}

const KEYSTONE: &str = include_str!("fixtures/ui_fix_66/keystone.lua");
const MERCHANT: &str = include_str!("fixtures/ui_fix_66/merchant.lua");

prefork_full_ui_case! {
fn original_chat_tooltip_shows_ruby_life_pools_key(env: &WowLuaEnv) {
    env.state().borrow_mut().populate_shipped_scenario();
    replay(env, "local mapID, level, checkAffixes = 399, 17, true", KEYSTONE);
}
}

prefork_full_ui_case! {
fn original_chat_tooltip_shows_blinding_vale_key(env: &WowLuaEnv) {
    env.state().borrow_mut().populate_shipped_scenario();
    replay(env, "local mapID, level = 584, 12", KEYSTONE);
}
}

prefork_full_ui_case! {
fn merchant_cursor_buys_copper_bar_once(env: &WowLuaEnv) {
    replay(env, "local index, item, price = 1, 2840, 75", MERCHANT);
}
}

prefork_full_ui_case! {
fn merchant_cursor_buys_spring_water_once(env: &WowLuaEnv) {
    replay(env, "local index, item, price = 2, 159, 110", MERCHANT);
}
}

const REFUNDABLE: &str = include_str!("fixtures/ui_fix_66/refundable.lua");

prefork_full_ui_case! {
fn refundable_copper_bar_uses_chosen_slot(env: &WowLuaEnv) {
    env.state().borrow_mut().merchant_item_refundable.insert(0, true);
    replay(env, "local index, item, price, slot = 1, 2840, 75, 4", REFUNDABLE);
}
}

prefork_full_ui_case! {
fn refundable_spring_water_uses_chosen_slot(env: &WowLuaEnv) {
    env.state().borrow_mut().merchant_item_refundable.insert(1, true);
    replay(env, "local index, item, price, slot = 2, 159, 110, 6", REFUNDABLE);
}
}
