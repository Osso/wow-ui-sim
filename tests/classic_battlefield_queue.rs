//! Battleground queues behind the stock minimap icon and queue status list of Classic.
#![cfg(classic_client_api)]

use wow_ui_sim::lua_api::WowLuaEnv;
#[cfg(vanilla_client_api)]
use wow_ui_sim::lua_api::state::BattlemasterOffer;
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
    env.state()
        .borrow_mut()
        .supply_battlefield_queue(BattlefieldQueue {
            status: BattlefieldStatus::Queued,
            index: 1,
            name: "Warsong Gulch".into(),
            suspended: true,
            ..Default::default()
        });
    env.exec(include_str!("classic_battlefield_queue/suspended.lua"))
        .expect("suspended battleground queue");
}

#[test]
fn the_stock_minimap_shows_the_time_to_enter() {
    let env = started_game();
    {
        let mut sim = env.state().borrow_mut();
        let deadline = sim.clock_elapsed() + std::time::Duration::from_secs(80);
        sim.supply_battlefield_queue(BattlefieldQueue {
            status: BattlefieldStatus::Confirm,
            index: 1,
            name: "Warsong Gulch".into(),
            expiration_deadline: Some(deadline),
            ..Default::default()
        });
        sim.lua_errors.clear();
    }
    env.fire_event_with_args("UPDATE_BATTLEFIELD_STATUS", &[rilua::Val::Num(1.0)])
        .expect("queue event");
    env.exec(include_str!("classic_battlefield_queue/confirm.lua"))
        .expect("offer to enter a battleground");
    assert_eq!(env.state().borrow().lua_errors, Vec::<String>::new());
}

#[test]
fn the_selected_battlefield_starts_at_the_first_available_one() {
    WowLuaEnv::new()
        .expect("Lua environment")
        .exec(include_str!("classic_battlefield_queue/selection.lua"))
        .expect("battlefield selection");
}

/// Mists does not load `Classic/BattlefieldFrame.lua`.
#[cfg(vanilla_client_api)]
#[test]
fn the_stock_battlemaster_window_joins_the_selected_instance() {
    let env = started_game();
    {
        let mut sim = env.state().borrow_mut();
        let rows = &sim.pvp_catalog.battlegrounds;
        let row = rows.iter().position(|row| row.name == "Warsong Gulch");
        sim.battlemaster_offer = BattlemasterOffer {
            battleground_row: Some(row.expect("Warsong Gulch in the battleground list")),
            instance_ids: vec![11, 12],
            can_join_as_group: true,
            ..Default::default()
        };
        sim.lua_errors.clear();
    }
    env.fire_event("BATTLEFIELDS_SHOW")
        .expect("battlemaster window");
    env.exec(include_str!("classic_battlefield_queue/window.lua"))
        .expect("join, port and leave through the stock window");
    assert_eq!(env.state().borrow().lua_errors, Vec::<String>::new());
}
