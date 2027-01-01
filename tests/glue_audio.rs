//! Glue music and ambience requests (`docs/specs/glue-state-r88ad.md`).
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;

/// The glue screens start and stop music and ambience.
#[test]
fn glue_audio_requests_reach_the_host() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        PlayGlueMusic(701)
        PlayGlueAmbience(702, 2)
        StopGlueMusic()
        local ok, message = pcall(PlayGlueMusic)
        assert(not ok and message:find("Usage: PlayGlueMusic(soundKitID)", 1, true), message)
        "#,
    )
    .unwrap_or_else(|error| panic!("{error}"));
    assert!(!env.state().borrow().glue_state.audio.requests.is_empty());
}
