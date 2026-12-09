#![cfg(feature = "client-retail")]

use wow_ui_sim::c_api::merchant_repair::{RepairCostRow, RepairItemKeys, RepairPricing};
use wow_ui_sim::lua_api::WowLuaEnv;

fn replay(env: &WowLuaEnv, inputs: &str, setup: &str, probe: &str) {
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    let common = include_str!("fixtures/ui_fix_65/common.lua");
    env.exec(&[inputs, common, setup, probe].join("\n"))
        .unwrap();
}

const BACKPACK: &str = include_str!("fixtures/ui_fix_67/backpack.lua");
const DELETE: &str = include_str!("fixtures/ui_fix_67/delete.lua");
const EQUIPMENT: &str = include_str!("fixtures/ui_fix_67/equipment.lua");
const CALENDAR: &str = include_str!("fixtures/ui_fix_67/calendar.lua");
const CALENDAR_ROW: &str = include_str!("fixtures/ui_fix_67/calendar_row.lua");
const CALENDAR_LINK: &str = include_str!("fixtures/ui_fix_67/calendar_link.lua");
const TOY: &str = include_str!("fixtures/ui_fix_67/toy.lua");
const REPAIR: &str = include_str!("fixtures/ui_fix_67/repair.lua");
const MERCHANT: &str = include_str!("fixtures/ui_fix_67/merchant.lua");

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
fn delete_no_restores_copper_bar_split(env: &WowLuaEnv) {
    replay(env, "local item, initial, amount = 2840, 8, 3", BACKPACK, DELETE);
}
}

prefork_full_ui_case! {
fn delete_no_restores_spring_water_split(env: &WowLuaEnv) {
    replay(env, "local item, initial, amount = 159, 7, 2", BACKPACK, DELETE);
}
}

prefork_full_ui_case! {
fn equip_set_relocates_teebus(env: &WowLuaEnv) {
    replay(env, "local saved, other = 1728, 212405", BACKPACK, EQUIPMENT);
}
}

prefork_full_ui_case! {
fn equip_set_relocates_phase_blade(env: &WowLuaEnv) {
    replay(env, "local saved, other = 212405, 1728", BACKPACK, EQUIPMENT);
}
}

prefork_full_ui_case! {
fn calendar_row_opens_copper_expedition(env: &WowLuaEnv) {
    replay(env, "local day, eventID, title = 15, 731, 'Copper Expedition'", CALENDAR, CALENDAR_ROW);
}
}

prefork_full_ui_case! {
fn calendar_row_opens_silver_expedition(env: &WowLuaEnv) {
    replay(env, "local day, eventID, title = 17, 732, 'Silver Expedition'", CALENDAR, CALENDAR_ROW);
}
}

prefork_full_ui_case! {
fn calendar_link_opens_copper_expedition(env: &WowLuaEnv) {
    replay(env, "local day, eventID, title = 15, 731, 'Copper Expedition'", CALENDAR, CALENDAR_LINK);
}
}

prefork_full_ui_case! {
fn calendar_link_opens_silver_expedition(env: &WowLuaEnv) {
    replay(env, "local day, eventID, title = 17, 732, 'Silver Expedition'", CALENDAR, CALENDAR_LINK);
}
}

prefork_full_ui_case! {
fn toy_piccolo_cooldown_refreshes(env: &WowLuaEnv) {
    replay(env, "local item, seconds, expected = 13379, 47, '46'", "", TOY);
}
}

prefork_full_ui_case! {
fn toy_beacon_cooldown_refreshes(env: &WowLuaEnv) {
    replay(env, "local item, seconds, expected = 166779, 31, '30'", "", TOY);
}
}

prefork_full_ui_case! {
fn repair_reports_short_funds_at_32_percent(env: &WowLuaEnv) {
    supply_repair_prices(env);
    replay(env, "local wear, price, wallet = 32, 34, 10", "", REPAIR);
}
}

prefork_full_ui_case! {
fn repair_reports_short_funds_at_67_percent(env: &WowLuaEnv) {
    supply_repair_prices(env);
    replay(env, "local wear, price, wallet = 67, 17, 16", "", REPAIR);
}
}

prefork_full_ui_case! {
fn merchant_restores_owned_teebus_before_purchase(env: &WowLuaEnv) {
    replay(env, "local owned, source, offerIndex, purchased, price = 1728, 4, 1, 2840, 75", BACKPACK, MERCHANT);
}
}

prefork_full_ui_case! {
fn merchant_restores_owned_phase_blade_before_purchase(env: &WowLuaEnv) {
    replay(env, "local owned, source, offerIndex, purchased, price = 212405, 6, 2, 159, 110", BACKPACK, MERCHANT);
}
}
