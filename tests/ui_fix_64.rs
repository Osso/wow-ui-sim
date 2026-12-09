#![cfg(feature = "client-retail")]
use wow_ui_sim::lua_api::WowLuaEnv;

fn replay(env: &WowLuaEnv, input: &str, probe: &str) {
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env.exec(&format!(
        "{input}\n{}\n{probe}",
        include_str!("fixtures/ui_fix_64/common.lua")
    ))
    .unwrap();
}

prefork_full_ui_case! {
fn pet_squirrel(env: &WowLuaEnv) {
    replay(env, r#"local id,name="BattlePet-0-00000001","Mechanical Squirrel""#, include_str!("fixtures/ui_fix_64/pet.lua"));
}
}

prefork_full_ui_case! {
fn pet_sprite_darter(env: &WowLuaEnv) {
    replay(env, r#"local id,name="BattlePet-0-00000002","Sprite Darter Hatchling""#, include_str!("fixtures/ui_fix_64/pet.lua"));
}
}

prefork_full_ui_case! {
fn link_palomino(env: &WowLuaEnv) {
    replay(env, r#"local id,name=23227,"Swift Palomino""#, include_str!("fixtures/ui_fix_64/mount_link.lua"));
}
}

prefork_full_ui_case! {
fn link_prowler(env: &WowLuaEnv) {
    replay(env, r#"local id,name=171850,"Llothien Prowler""#, include_str!("fixtures/ui_fix_64/mount_link.lua"));
}
}

prefork_full_ui_case! {
fn quest_expedition(env: &WowLuaEnv) {
    replay(env, r#"local id,name=80000,"The Lost Expedition""#, include_str!("fixtures/ui_fix_64/quest.lua"));
}
}

prefork_full_ui_case! {
fn quest_gates(env: &WowLuaEnv) {
    replay(env, r#"local id,name=80001,"Defending the Gates""#, include_str!("fixtures/ui_fix_64/quest.lua"));
}
}

prefork_full_ui_case! {
fn auction_sword(env: &WowLuaEnv) {
    replay(env, r#"local id=901"#, include_str!("fixtures/ui_fix_64/auction.lua"));
}
}

prefork_full_ui_case! {
fn auction_pants(env: &WowLuaEnv) {
    replay(env, r#"local id=902"#, include_str!("fixtures/ui_fix_64/auction.lua"));
}
}

prefork_full_ui_case! {
fn mount_horse(env: &WowLuaEnv) {
    replay(env, r#"local id,spell=6,458"#, include_str!("fixtures/ui_fix_64/mount_use.lua"));
}
}

prefork_full_ui_case! {
fn mount_palomino(env: &WowLuaEnv) {
    replay(env, r#"local id,spell=91,23227"#, include_str!("fixtures/ui_fix_64/mount_use.lua"));
}
}

prefork_full_ui_case! {
fn local_auction_escrow(env: &WowLuaEnv) {
    replay(env, "", include_str!("fixtures/ui_fix_64/auction_local.lua"));
}
}
