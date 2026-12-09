#![cfg(feature = "client-retail")]

use wow_ui_sim::c_api::merchant_repair::{RepairCostRow, RepairItemKeys, RepairPricing};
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

fn supply_repair_prices(env: &WowLuaEnv) {
    // Synthetic rates for Teebu's weapon subclass; no native rates are assumed.
    let mut pricing = RepairPricing::default();
    pricing.item_keys.insert(
        1728,
        RepairItemKeys {
            cost: 10,
            stored_cost: 10,
            quality: 30,
        },
    );
    let mut row = RepairCostRow::default();
    row.weapon[7] = 0.5;
    pricing.costs.insert(10, row);
    pricing.quality.insert(30, 1.0);
    env.state().borrow_mut().merchant_repair_pricing = Some(pricing);
}

prefork_full_ui_case! {
fn equipped_repair_pays_supplied_quote(env: &WowLuaEnv) {
    supply_repair_prices(env);
    replay(env, "local wear, price, wallet = 32, 34, 100", REPAIR);
}
}

prefork_full_ui_case! {
fn equipped_repair_refuses_short_funds_without_pickup(env: &WowLuaEnv) {
    supply_repair_prices(env);
    replay(env, "local wear, price, wallet = 67, 17, 16", REPAIR);
}
}

prefork_full_ui_case! {
fn equipped_repair_without_quote_does_not_pick_up(env: &WowLuaEnv) {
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
