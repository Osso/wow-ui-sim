//! The stock guild finder entry reads the reason that disables the club finder.
//! Wrath has no club finder.
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;

fn click_guild_finder_entry(env: &WowLuaEnv) -> (bool, Option<String>) {
    env.eval(include_str!("club_finder_disable_reason/entry.lua"))
        .expect("stock guild finder entry")
}

#[test]
fn the_guild_finder_entry_opens_unless_the_account_is_muted() {
    let env = WowLuaEnv::new().expect("Lua environment");
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, ScreenKind::Game);
    env.exec(r#"assert(C_AddOns.LoadAddOn("Blizzard_Communities"))"#)
        .expect("load Blizzard_Communities");

    assert_eq!(click_guild_finder_entry(&env), (true, None));

    env.state().borrow_mut().social_restrictions.is_muted = true;
    let muted_text: String = env
        .eval("return COMMUNITY_FEATURE_UNAVAILABLE_MUTED")
        .expect("stock muted text");
    assert_eq!(click_guild_finder_entry(&env), (false, Some(muted_text)));
}

#[test]
fn the_disable_reason_follows_the_native_order() {
    const VETERAN_TRIAL_ACCOUNT: i32 = 4;
    let env = WowLuaEnv::new().expect("Lua environment");
    let ordinary_account = env.state().borrow().account_type.account_type;
    // muted, squelched, veteran trial
    for (muted, squelched, veteran_trial, expected) in [
        (false, false, false, "nil"),
        (false, false, true, "2"),
        (false, true, false, "1"),
        (false, true, true, "1"),
        (true, false, false, "0"),
        (true, true, true, "0"),
    ] {
        {
            let mut sim = env.state().borrow_mut();
            sim.social_restrictions.is_muted = muted;
            sim.social_restrictions.is_squelched = squelched;
            sim.account_type.account_type = if veteran_trial {
                VETERAN_TRIAL_ACCOUNT
            } else {
                ordinary_account
            };
        }
        env.exec(&format!(
            "assert(select('#', C_ClubFinder.GetClubFinderDisableReason()) == 1)
             assert(C_ClubFinder.GetClubFinderDisableReason() == {expected})"
        ))
        .unwrap_or_else(|error| panic!("{muted} {squelched} {veteran_trial}: {error}"));
    }
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[test]
fn a_silenced_player_has_the_silenced_reason() {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.state().borrow_mut().social_restrictions.is_silenced = true;
    env.exec("assert(C_ClubFinder.GetClubFinderDisableReason() == 1)")
        .expect("silenced player");
}
