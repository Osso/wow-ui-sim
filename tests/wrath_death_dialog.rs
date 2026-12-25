//! The stock DEATH window of Wrath (`FrameXML/StaticPopup.lua:1125`).
#![cfg(feature = "client-wrath")]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn a_release_turns_the_dead_player_into_a_ghost() {
    WowLuaEnv::new()
        .expect("Lua environment")
        .exec(
            r#"
            A_Admin.SetPlayerHealth(0, 650)
            A_Admin.SetReleaseTimeRemaining(-1)
            assert(GetReleaseTimeRemaining() == -1 and UnitIsDead("player"))
            RepopMe()
            assert(UnitIsGhost("player") and not UnitIsDead("player"))
            assert(GetReleaseTimeRemaining() == 0)
            "#,
        )
        .expect("release");
}
