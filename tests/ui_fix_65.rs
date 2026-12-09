#![cfg(feature = "client-retail")]
use wow_ui_sim::lua_api::WowLuaEnv;

const AUCTION: &str = include_str!("fixtures/ui_fix_65/auction.lua");
const PET: &str = include_str!("fixtures/ui_fix_65/pet.lua");

fn replay(env: &WowLuaEnv, input: &str, setup: &str, probe: &str) {
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    let common = include_str!("fixtures/ui_fix_65/common.lua");
    env.exec(&format!("{input}\n{common}\n{setup}\n{probe}"))
        .unwrap();
}

prefork_full_ui_case! {
fn refusal_1(env: &WowLuaEnv) {
    replay(env, "local id, price = 101, 2500", AUCTION, include_str!("fixtures/ui_fix_65/refusal.lua"));
}
}

prefork_full_ui_case! {
fn refusal_2(env: &WowLuaEnv) {
    replay(env, "local id, price = 102, 2700", AUCTION, include_str!("fixtures/ui_fix_65/refusal.lua"));
}
}

prefork_full_ui_case! {
fn journal_1(env: &WowLuaEnv) {
    replay(env, "local id, other = 'BattlePet-0-00000001', 'BattlePet-0-00000002'", PET, include_str!("fixtures/ui_fix_65/dismiss.lua"));
}
}

prefork_full_ui_case! {
fn journal_2(env: &WowLuaEnv) {
    replay(env, "local id, other = 'BattlePet-0-00000002', 'BattlePet-0-00000001'", PET, include_str!("fixtures/ui_fix_65/dismiss.lua"));
}
}

prefork_full_ui_case! {
fn pet_action_1(env: &WowLuaEnv) {
    replay(env, "local id = 'BattlePet-0-00000001'", PET, include_str!("fixtures/ui_fix_65/pet_action.lua"));
}
}

prefork_full_ui_case! {
fn pet_action_2(env: &WowLuaEnv) {
    replay(env, "local id = 'BattlePet-0-00000002'", PET, include_str!("fixtures/ui_fix_65/pet_action.lua"));
}
}

prefork_full_ui_case! {
fn invoice_1(env: &WowLuaEnv) {
    replay(env, "local id, price, count, seller = 101, 2500, 1, 'SellerOne'", AUCTION, include_str!("fixtures/ui_fix_65/invoice.lua"));
}
}

prefork_full_ui_case! {
fn invoice_2(env: &WowLuaEnv) {
    replay(env, "local id, price, count, seller = 102, 2700, 2, 'SellerTwo'", AUCTION, include_str!("fixtures/ui_fix_65/invoice.lua"));
}
}

prefork_full_ui_case! {
fn taxi_1(env: &WowLuaEnv) {
    replay(env, "local slot, price = 2, 40", "", include_str!("fixtures/ui_fix_65/taxi.lua"));
}
}

prefork_full_ui_case! {
fn taxi_2(env: &WowLuaEnv) {
    replay(env, "local slot, price = 3, 75", "", include_str!("fixtures/ui_fix_65/taxi.lua"));
}
}
