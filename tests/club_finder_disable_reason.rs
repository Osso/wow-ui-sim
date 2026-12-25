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
