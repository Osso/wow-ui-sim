//! Globals that Mists, Era and Anniversary vendor code calls.
#![cfg(classic_client_api)]

use wow_ui_sim::lua_api::WowLuaEnv;

/// `Blizzard_FrameXMLBase/{Vanilla,Mists}/Constants.lua` give the caps.
#[test]
fn player_level_cap_is_the_cap_of_the_client() {
    let cap = if cfg!(feature = "client-mists") {
        90
    } else {
        60
    };
    let env = WowLuaEnv::new().unwrap();
    env.exec(&format!(
        r#"
        assert(GetMaxPlayerLevel() == {cap}, GetMaxPlayerLevel())
        assert(GetMaxLevelForPlayerExpansion() == {cap})
        assert(GetMaxLevelForLatestExpansion() == {cap})
        assert(GetMaxLevelForExpansionLevel(0) == 60)
        assert(GetMaxLevelForExpansionLevel(1) == 70)
        "#
    ))
    .unwrap();
}
