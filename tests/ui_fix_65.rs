#![cfg(feature = "client-retail")]
use crate::common::player_cast::run_with_cast_ends;
use wow_ui_sim::lua_api::{WowLuaEnv, state::MovementState};

const AUCTION: &str = include_str!("fixtures/ui_fix_65/auction.lua");
const PET: &str = include_str!("fixtures/ui_fix_65/pet.lua");

fn replay(env: &WowLuaEnv, input: &str, setup: &str, probe: &str) {
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    let common = include_str!("fixtures/ui_fix_65/common.lua");
    run_with_cast_ends(env, &format!("{input}\n{common}\n{setup}\n{probe}"));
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

prefork_full_ui_case! {
fn original_journal_names_default_pet_species(env: &WowLuaEnv) {
    replay(env, "", PET, include_str!("fixtures/ui_fix_65/species.lua"));
}
}

prefork_full_ui_case! {
fn placed_mounts_switch_active_mount(env: &WowLuaEnv) {
    replay(env, "", "", include_str!("fixtures/ui_fix_65/mount_switch.lua"));
}
}

prefork_full_ui_case! {
fn quest_requirements_1(env: &WowLuaEnv) {
    replay(env, "local id, title, objective = 80000, 'Expedition supplies', 'Pack a lantern'", "", include_str!("fixtures/ui_fix_65/quest.lua"));
}
}

prefork_full_ui_case! {
fn quest_requirements_2(env: &WowLuaEnv) {
    replay(env, "local id, title, objective = 80001, 'Gate supplies', 'Fetch spare bolts'", "", include_str!("fixtures/ui_fix_65/quest.lua"));
}
}

prefork_full_ui_case! {
fn swimming_binding_toggles_stance_on_press_only(env: &WowLuaEnv) {
    for sitting in [false, true] {
        env.state().borrow_mut().player.movement = MovementState {
            swimming: true,
            sitting,
            ..Default::default()
        };
        env.exec("RunBinding('SITORSTAND', 'down')").unwrap();
        let pressed = env.state().borrow().player.movement.clone();
        assert_eq!(pressed.sitting, !sitting, "swimming does not suppress the stance request");
        assert!(pressed.descending, "press also requests descent");
        env.exec("RunBinding('SITORSTAND', 'up')").unwrap();
        let released = env.state().borrow().player.movement.clone();
        assert_eq!(released.sitting, !sitting, "release does not repeat the stance request");
        assert!(!released.descending, "release clears the descent request");
    }
}
}
