//! Glue music and ambience requests (`docs/specs/glue-state-r88ad.md`).

use wow_ui_sim::lua_api::WowLuaEnv;

/// The glue screens start and stop music and ambience.
#[test]
fn glue_audio_requests_reach_the_host() {
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_mode(wow_ui_sim::screen::ScreenKind::Login);
    env.exec(
        r#"
        PlayGlueMusic(701)
        PlayGlueAmbience(702, 2)
        StopGlueMusic()
        "#,
    )
    .unwrap_or_else(|error| panic!("{error}"));
    assert!(!env.state().borrow().glue_state.audio.requests.is_empty());
}
