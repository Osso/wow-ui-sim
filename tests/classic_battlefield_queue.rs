//! Battleground queues behind the stock minimap icon and queue status list of Classic.
#![cfg(classic_client_api)]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;

#[test]
fn the_stock_minimap_shows_a_battleground_queue_and_no_empty_slot() {
    let env = WowLuaEnv::new().expect("Lua environment");
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, ScreenKind::Game);

    env.exec(include_str!("classic_battlefield_queue/queue.lua"))
        .expect("stock battleground queue flow");
}
