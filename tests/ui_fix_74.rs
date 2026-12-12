#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

const CLOCK: &str = include_str!("fixtures/ui_fix_65/common.lua");
const MOUNT: &str = include_str!("fixtures/ui_fix_74/mount.lua");
const WEAPON: &str = include_str!("fixtures/ui_fix_74/weapon.lua");
const ARMOR: &str = include_str!("fixtures/ui_fix_74/armor.lua");

fn replay(env: &WowLuaEnv, input: &str, script: &str) {
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env.exec(&[input, CLOCK, script].join("\n")).unwrap();
}

prefork_full_ui_case! {
fn mount_swift_palomino_description(env: &WowLuaEnv) {
    replay(env, "local spell,title,description=23227,'Swift Palomino','Summons and dismisses a rideable Swift Palomino.'", MOUNT);
}
}

prefork_full_ui_case! {
fn mount_llothien_prowler_description(env: &WowLuaEnv) {
    replay(env, "local spell,title,description=171850,'Llothien Prowler','Summons and dismisses your Llothien Prowler.'", MOUNT);
}
}

prefork_full_ui_case! {
fn backpack_compare_mallet_to_teebu(env: &WowLuaEnv) {
    replay(env, "local slot,worn,bag,wornName,bagName=16,1728,251100,[[Teebu's Blazing Longsword]],'Malfeasance Mallet'", WEAPON);
}
}

prefork_full_ui_case! {
fn backpack_compare_teebu_to_mallet(env: &WowLuaEnv) {
    replay(env, "local slot,worn,bag,wornName,bagName=16,251100,1728,'Malfeasance Mallet',[[Teebu's Blazing Longsword]]", WEAPON);
}
}

prefork_full_ui_case! {
fn backpack_compare_helm_control(env: &WowLuaEnv) {
    replay(env, "local slot,worn,bag,wornName,bagName=1,221125,211993,'Helm of the Righteous Crusade',[[Entombed Seraph's Casque]]", WEAPON);
}
}

prefork_full_ui_case! {
fn journal_clasp_cloth(env: &WowLuaEnv) {
    replay(env, "local item,slot,material,title=251102,'Waist','Cloth','Clasp of Compliance'", ARMOR);
}
}

prefork_full_ui_case! {
fn journal_cuffs_leather(env: &WowLuaEnv) {
    replay(env, "local item,slot,material,title=251103,'Wrist','Leather','Custodial Cuffs'", ARMOR);
}
}
