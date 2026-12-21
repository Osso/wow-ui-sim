//! Immediate removal regression for known and unknown frame events.
#![cfg(any(feature = "client-retail", feature = "client-ptr"))]

use wow_ui_sim::lua_api::WowLuaEnv;

const FIXTURE: &str = include_str!("fixtures/frame_unregister_unknown.lua");

#[test]
fn unregister_unknown_preserves_known_event_delivery_and_strict_registration() {
    let env = WowLuaEnv::new().expect("create bare simulator environment");
    env.exec(FIXTURE)
        .expect("unknown-name rejection and known-event listener lifecycle");
}
