//! Battleground queues behind the stock minimap icon and queue status list of Classic.
#![cfg(classic_client_api)]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{BattlefieldQueue, BattlefieldStatus};
use wow_ui_sim::screen::ScreenKind;

fn started_game() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Lua environment");
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, ScreenKind::Game);
    env
}

#[test]
fn the_stock_minimap_shows_a_battleground_queue_and_no_empty_slot() {
    started_game()
        .exec(include_str!("classic_battlefield_queue/queue.lua"))
        .expect("stock battleground queue flow");
}

#[test]
fn the_stock_queue_entry_shows_a_suspended_queue() {
    let env = started_game();
    env.state().borrow_mut().battlefield_queue = BattlefieldQueue {
        status: BattlefieldStatus::Queued,
        index: 1,
        name: "Warsong Gulch".into(),
        suspended: true,
        ..Default::default()
    };
    env.exec(include_str!("classic_battlefield_queue/suspended.lua"))
        .expect("suspended battleground queue");
}
