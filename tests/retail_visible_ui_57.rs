#![cfg(feature = "client-retail")]
use wow_ui_sim::lua_api::WowLuaEnv;

fn replay(env: &WowLuaEnv, input: &str, script: &str) {
    env.set_screen_size(1600.0, 1200.0);
    env.exec(&[input, include_str!("fixtures/ui_fix_76/common.lua"), script].join("\n" )).unwrap();
}

prefork_full_ui_case! {
fn achievement_level20_status(env: &WowLuaEnv) {
    replay(env, "local id = 7", include_str!("fixtures/ui_fix_76/achievement.lua"));
}
}

prefork_full_ui_case! {
fn achievement_explorer_status(env: &WowLuaEnv) {
    replay(env, "local id = 42", include_str!("fixtures/ui_fix_76/achievement.lua"));
}
}

prefork_full_ui_case! {
fn macro_frostbolt_cooldown(env: &WowLuaEnv) {
    replay(env, "local id, duration = 116, 37", include_str!("fixtures/ui_fix_76/macro.lua"));
}
}

prefork_full_ui_case! {
fn macro_fireball_cooldown(env: &WowLuaEnv) {
    replay(env, "local id, duration = 133, 59", include_str!("fixtures/ui_fix_76/macro.lua"));
}
}

prefork_full_ui_case! {
fn toy_board_link_quality(env: &WowLuaEnv) {
    replay(env, "local id, quality = 119210, 1", include_str!("fixtures/ui_fix_76/toy.lua"));
}
}

prefork_full_ui_case! {
fn toy_ball_link_quality(env: &WowLuaEnv) {
    replay(env, "local id, quality = 104324, 2", include_str!("fixtures/ui_fix_76/toy.lua"));
}
}

prefork_full_ui_case! {
fn patient_caption(env: &WowLuaEnv) {
    replay(env, "local label, mask, titleFormat = 'the Patient', 137, '%s the Patient'", include_str!("fixtures/ui_fix_76/title.lua"));
}
}

prefork_full_ui_case! {
fn explorer_caption(env: &WowLuaEnv) {
    replay(env, "local label, mask, titleFormat = 'the Explorer', 47, '%s the Explorer'", include_str!("fixtures/ui_fix_76/title.lua"));
}
}

prefork_full_ui_case! {
fn ambassador_prefix_caption(env: &WowLuaEnv) {
    replay(env, "local label, mask, titleFormat = 'Ambassador', 98, 'Ambassador %s'", include_str!("fixtures/ui_fix_76/title.lua"));
}
}
