#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

const CLOCK: &str = include_str!("fixtures/ui_fix_65/common.lua");
const BACKPACK: &str = include_str!("fixtures/ui_fix_67/backpack.lua");
const CHAT: &str = include_str!("fixtures/ui_fix_68/chat.lua");
const EQUIPMENT: &str = include_str!("fixtures/ui_fix_69/equipment.lua");
const WARDROBE: &str = include_str!("fixtures/ui_fix_69/wardrobe.lua");
const JOURNAL: &str = include_str!("fixtures/ui_fix_69/journal.lua");
const MAIL: &str = include_str!("fixtures/ui_fix_69/mail.lua");

fn replay(env: &WowLuaEnv, input: &str, setup: &str, script: &str) {
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env.exec(&[input, CLOCK, setup, script].join("\n")).unwrap();
}

fn replay_wardrobe(env: &WowLuaEnv, input: &str) {
    env.exec(include_str!("fixtures/ui_fix_69/wardrobe-catalog.lua"))
        .unwrap();
    for entry in &mut env.state().borrow_mut().transmog_sets.entries {
        let description = match entry.set_id {
            9201 => "Normal",
            9202 => "Heroic",
            _ => continue,
        };
        entry.description = Some(description.into());
    }
    replay(env, input, CHAT, WARDROBE);
}

prefork_full_ui_case! {
fn equipment_hover_reports_lost_main_hand(env: &WowLuaEnv) {
    replay(env, "local saved, other, slotIndex, slotButton, slotLabel = 212405, 1728, 16, 'CharacterMainHandSlot', 'MAINHANDSLOT'", BACKPACK, EQUIPMENT);
}
}

prefork_full_ui_case! {
fn equipment_hover_reports_lost_head(env: &WowLuaEnv) {
    replay(env, "local saved, other, slotIndex, slotButton, slotLabel = 221125, 211993, 1, 'CharacterHeadSlot', 'HEADSLOT'", BACKPACK, EQUIPMENT);
}
}

prefork_full_ui_case! {
fn ordinary_wardrobe_link_selects_warrior_base(env: &WowLuaEnv) {
    replay_wardrobe(env, "local previous, target, base, class, expected = 9201, 9101, 9101, 1, 'Warrior test set'");
}
}

prefork_full_ui_case! {
fn ordinary_wardrobe_link_selects_paladin_variant(env: &WowLuaEnv) {
    replay_wardrobe(env, "local previous, target, base, class, expected = 9101, 9202, 9201, 2, 'Paladin test variant'");
}
}

prefork_full_ui_case! {
fn terrace_loot_filters_head_and_wrist(env: &WowLuaEnv) {
    replay(env, "local instance, total, heads, wrists, trinket = 1300, 31, 2, 2, 250246; local headItem, wristItem, nativeTrinket = 251119, 251108, 250257", "", JOURNAL);
}
}

prefork_full_ui_case! {
fn manaforge_loot_filters_head_and_wrist(env: &WowLuaEnv) {
    replay(env, "local instance, total, heads, wrists, trinket = 1302, 132, 4, 9, 242394; local headItem, wristItem, nativeTrinket = 237525, 237534, 242394", "", JOURNAL);
}
}

prefork_full_ui_case! {
fn mailbox_reports_full_bags_for_teebus(env: &WowLuaEnv) {
    replay(env, "local item = 1728", "", MAIL);
}
}

prefork_full_ui_case! {
fn mailbox_reports_full_bags_for_crusader_helm(env: &WowLuaEnv) {
    replay(env, "local item = 221125", "", MAIL);
}
}
