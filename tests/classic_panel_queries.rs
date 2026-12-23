//! Queries that the Settings code of Mists, Era and Anniversary calls. Each one
//! was a nil call inside a `secureexecuterange` callback, so the panel lost rows.

#![cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn run(code: &str) {
    WowLuaEnv::new()
        .expect("Failed to create Lua environment")
        .exec(code)
        .unwrap();
}

#[test]
fn language_settings_read_the_available_locales() {
    run(r#"
        local locales = { GetAvailableLocales() }
        assert(#locales > 1 and locales[1] == "enUS", #locales)
    "#);
}

#[test]
fn social_settings_read_the_mute_state() {
    run("assert(C_SocialRestrictions.IsMuted() == false)");
}
