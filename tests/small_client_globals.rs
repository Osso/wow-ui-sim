//! Small globals that every client but Wrath has: sound entries, name declension, survey cases
//! (docs/specs/small-client-globals.md).
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn check(lua: &str) {
    WowLuaEnv::new().unwrap().exec(lua).unwrap();
}

#[test]
fn a_sound_kit_of_the_simulator_has_one_entry() {
    check(
        r#"
        assert(GetSoundEntryCount(850) == 1 and GetSoundEntryCount("850") == 1)
        assert(GetSoundEntryCount(850.9) == 1)
        assert(GetSoundEntryCount(4000000) == 0 and GetSoundEntryCount(-1) == 0)
        local ok, message = pcall(GetSoundEntryCount)
        assert(not ok and message:find("Usage: GetSoundEntryCount(soundKitID)", 1, true), message)
        "#,
    );
}
