#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{SpellFlyoutInfo, SpellFlyoutSlot};
use wow_ui_sim::lua_api::state_types::CollectionAction;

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

fn replay_native_appearance(env: &WowLuaEnv, input: &str) {
    let mut sim = env.state().borrow_mut();
    // Replace any stock scenario rows that already use the measured source IDs.
    sim.world
        .transmog_appearances
        .retain(|row| !matches!(row.source_id, 15 | 19));
    for id in [15, 19] {
        sim.transmog_appearance_sources.remove(&id);
    }
    drop(sim);
    replay(env, input, APPEARANCE);
}

prefork_full_ui_case! {
fn wardrobe_appearance_link_opens_recruits_shirt(env: &WowLuaEnv) {
    replay_native_appearance(env, "local from, to = 4, 3");
}
}

prefork_full_ui_case! {
fn wardrobe_appearance_link_opens_worn_shortsword(env: &WowLuaEnv) {
    replay_native_appearance(env, "local from, to = 3, 4");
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

fn check_tutorial_flyout(env: &WowLuaEnv, id: u32, first: u32, override_id: u32) {
    env.state()
        .borrow_mut()
        .action_collections
        .insert(1, CollectionAction::Flyout(id));
    let lookup = format!("TutorialHelper:GetActionButtonBySpellID({first})");
    let expected = format!("Error: No flyout found for ID={id}");
    let error = env.exec(&lookup).expect_err(&expected);
    assert!(error.to_string().contains(&expected), "{error}");

    let member_checks = format!(
        "assert({lookup} == ActionButton1);
         assert(TutorialHelper:GetActionButtonBySpellID({override_id}) == nil);
         assert(FlyoutHasSpell({id}, {override_id}) == false)"
    );
    for is_known in [false, true] {
        let slot = SpellFlyoutSlot {
            spell_id: first,
            override_spell_id: override_id,
            is_known,
            ..Default::default()
        };
        let flyout = SpellFlyoutInfo {
            slots: vec![slot],
            ..Default::default()
        };
        env.state().borrow_mut().spell_flyouts.insert(id, flyout);
        env.exec(&member_checks).unwrap();
    }
}

prefork_full_ui_case! {
fn tutorial_missing_flyout_93201_raises_error(env: &WowLuaEnv) {
    check_tutorial_flyout(env, 93201, 3567, 3563);
}
}

prefork_full_ui_case! {
fn tutorial_missing_flyout_93202_raises_error(env: &WowLuaEnv) {
    check_tutorial_flyout(env, 93202, 3563, 3567);
}
}
