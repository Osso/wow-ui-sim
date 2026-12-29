//! The craft functions of `C_LegendaryCrafting` over supplied runeforge observations.

#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn a_supplied_base_item_can_be_previewed_and_crafted() {
    let env = WowLuaEnv::new().expect("create environment");
    env.exec(include_str!("fixtures/runeforge_crafting.lua"))
        .expect("runeforge crafting");
}
