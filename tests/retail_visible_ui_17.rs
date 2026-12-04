#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

prefork_full_ui_case! {
fn original_quest_session_stop(env: &WowLuaEnv) {
    env.exec(include_str!("fixtures/retail_visible_ui_17/quest_stop.lua")).unwrap();
}
}
