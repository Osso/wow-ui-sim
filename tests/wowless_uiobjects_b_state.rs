#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn namespace_state_does_not_publish_simulator_fields() {
    WowLuaEnv::new()
        .unwrap()
        .exec(include_str!("fixtures/namespace_state_visibility.lua"))
        .unwrap();
}
