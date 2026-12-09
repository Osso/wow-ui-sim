#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

const SCORE: &str = include_str!("fixtures/ui_fix_68/score.lua");
const APPEARANCE: &str = include_str!("fixtures/ui_fix_68/appearance.lua");
const CUSTOM_SET: &str = include_str!("fixtures/ui_fix_68/custom_set.lua");

fn replay(env: &WowLuaEnv, input: &str, probe: &str) {
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    let clock = include_str!("fixtures/ui_fix_65/common.lua");
    let chat = include_str!("fixtures/ui_fix_68/chat.lua");
    env.exec(&[input, clock, chat, probe].join("\n")).unwrap();
}

prefork_full_ui_case! {
fn score_link_shows_timed_stonevault_without_previous_best(env: &WowLuaEnv) {
    replay(env, "local id, mapID, level, timed, name = 501, 2341, 4, 1, 'Stonevault'", SCORE);
}
}

prefork_full_ui_case! {
fn score_link_shows_overtime_ara_kara_without_previous_best(env: &WowLuaEnv) {
    replay(env, "local id, mapID, level, timed, name = 503, 2357, 11, 0, 'Ara-Kara'", SCORE);
}
}

prefork_full_ui_case! {
fn wardrobe_appearance_link_opens_head_from_swords(env: &WowLuaEnv) {
    replay(env, "local from, to = 2, 1", APPEARANCE);
}
}

prefork_full_ui_case! {
fn wardrobe_appearance_link_opens_swords_from_head(env: &WowLuaEnv) {
    replay(env, "local from, to = 1, 2", APPEARANCE);
}
}

prefork_full_ui_case! {
fn two_source_custom_set_link_opens_dressing_room(env: &WowLuaEnv) {
    replay(env, "local ids = {190101, 190102}", CUSTOM_SET);
}
}

prefork_full_ui_case! {
fn three_source_custom_set_link_opens_dressing_room(env: &WowLuaEnv) {
    replay(env, "local ids = {190201, 190202, 190203}", CUSTOM_SET);
}
}
