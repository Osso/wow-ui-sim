#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

const CLOCK: &str = include_str!("fixtures/ui_fix_65/common.lua");
const BACKPACK: &str = include_str!("fixtures/ui_fix_67/backpack.lua");
const OWNED: &str = include_str!("fixtures/ui_fix_70/owned.lua");
const TRADE: &str = include_str!("fixtures/ui_fix_70/trade.lua");
const SOCKET: &str = include_str!("fixtures/ui_fix_70/socket.lua");
const DURABILITY: &str = include_str!("fixtures/ui_fix_70/durability.lua");
const MOUNT_EQUIPMENT: &str = include_str!("fixtures/ui_fix_70/mount_equipment.lua");
const HEIRLOOM: &str = include_str!("fixtures/ui_fix_70/heirloom.lua");

fn replay(env: &WowLuaEnv, input: &str, setup: &str, script: &str) {
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env.exec(&[input, CLOCK, BACKPACK, setup, script].join("\n")).unwrap();
}

prefork_full_ui_case! {
fn trade_sword_level(env: &WowLuaEnv) {
    replay(env, "local item, kind, increase, gem, checkLevel = 1728, 'Prismatic', 4, 1, true", OWNED, TRADE);
}
}

prefork_full_ui_case! {
fn trade_shoes_level(env: &WowLuaEnv) {
    replay(env, "local item, kind, increase, gem, checkLevel = 232726, 'Red', 7, 2, true", OWNED, TRADE);
}
}

prefork_full_ui_case! {
fn trade_sword_socket(env: &WowLuaEnv) {
    replay(env, "local item, kind, increase, gem = 1728, 'Prismatic', 4, 1", OWNED, TRADE);
}
}

prefork_full_ui_case! {
fn trade_shoes_socket(env: &WowLuaEnv) {
    replay(env, "local item, kind, increase, gem = 232726, 'Red', 7, 2", OWNED, TRADE);
}
}

prefork_full_ui_case! {
fn socket_sword_level(env: &WowLuaEnv) {
    replay(env, "local item, kind, increase, gem = 1728, 'Prismatic', 4, 1", OWNED, SOCKET);
}
}

prefork_full_ui_case! {
fn socket_helm_level(env: &WowLuaEnv) {
    replay(env, "local item, kind, increase, gem = 221125, 'Red', 6, 3", OWNED, SOCKET);
}
}

prefork_full_ui_case! {
fn swap_weapon_durability(env: &WowLuaEnv) {
    replay(env, "local slot, worn, fresh, button, wearMax, freshMax = 16, 1728, 212405, 'CharacterMainHandSlot', 100, 120", "", DURABILITY);
}
}

prefork_full_ui_case! {
fn swap_helm_durability(env: &WowLuaEnv) {
    replay(env, "local slot, worn, fresh, button, wearMax, freshMax = 1, 221125, 211993, 'CharacterHeadSlot', 80, 90", "", DURABILITY);
}
}

prefork_full_ui_case! {
fn drop_mount_equipment_168416(env: &WowLuaEnv) {
    replay(env, "local item, other = 168416, 168417", "", MOUNT_EQUIPMENT);
}
}

prefork_full_ui_case! {
fn drop_mount_equipment_168417(env: &WowLuaEnv) {
    replay(env, "local item, other = 168417, 168416", "", MOUNT_EQUIPMENT);
}
}

prefork_full_ui_case! {
fn create_heirloom_helm_in_carried_bag(env: &WowLuaEnv) {
    replay(env, "local item, uncollected = 122245, 122355", "", HEIRLOOM);
}
}

prefork_full_ui_case! {
fn create_heirloom_shoulders_in_carried_bag(env: &WowLuaEnv) {
    replay(env, "local item, uncollected = 122355, 122245", "", HEIRLOOM);
}
}

prefork_full_ui_case! {
fn swap_weapon_durability_displaced(env: &WowLuaEnv) {
    replay(env, "local check = 'displaced'; local slot, worn, fresh, button, wearMax, freshMax = 16, 1728, 212405, 'CharacterMainHandSlot', 100, 120", "", DURABILITY);
}
}

prefork_full_ui_case! {
fn swap_weapon_durability_warning(env: &WowLuaEnv) {
    replay(env, "local check = 'warning'; local slot, worn, fresh, button, wearMax, freshMax = 16, 1728, 212405, 'CharacterMainHandSlot', 100, 120", "", DURABILITY);
}
}

prefork_full_ui_case! {
fn swap_helm_durability_displaced(env: &WowLuaEnv) {
    replay(env, "local check = 'displaced'; local slot, worn, fresh, button, wearMax, freshMax = 1, 221125, 211993, 'CharacterHeadSlot', 80, 90", "", DURABILITY);
}
}

prefork_full_ui_case! {
fn swap_helm_durability_warning(env: &WowLuaEnv) {
    replay(env, "local check = 'warning'; local slot, worn, fresh, button, wearMax, freshMax = 1, 221125, 211993, 'CharacterHeadSlot', 80, 90", "", DURABILITY);
}
}

const MOUNT_LINK: &str = include_str!("fixtures/ui_fix_70/mount_link.lua");

fn supply_mount_link_rows(env: &WowLuaEnv, spell: u32, display: u32, matches: usize) {
    use wow_ui_sim::lua_api::state_types::{MountLinkDisplay, MountLinkModel};
    let mut state = env.state().borrow_mut();
    let mount = state.world.mounts.iter_mut().find(|mount| mount.mount_id == 6).unwrap();
    mount.spell_id = spell;
    let selection = mount.link_selection.get_or_insert_with(Default::default);
    selection.display_rows = [(0, true), (140, false), (display, true), (display - 1, true)]
        .map(|(display_id, passes)| MountLinkDisplay { display_id, passes }).into();
    selection.model_rows = vec![MountLinkModel {
        display_id: display,
        replacement: 947,
        customization_text: "IIJIIs".into(),
    }; matches];
}

prefork_full_ui_case! {
fn mount_link_uses_first_passing_display_and_one_model(env: &WowLuaEnv) {
    supply_mount_link_rows(env, 430, 731, 1);
    replay(env, "local spell, display, caption, custom = 430, 947, 'Drink', 'IIJIIs'", "", MOUNT_LINK);
}
}

prefork_full_ui_case! {
fn mount_link_does_not_replace_display_with_two_models(env: &WowLuaEnv) {
    supply_mount_link_rows(env, 1064, 805, 2);
    replay(env, "local spell, display, caption, custom = 1064, 805, 'Chain Heal', ''", "", MOUNT_LINK);
}
}
