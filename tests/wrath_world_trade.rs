//! Original Wrath FrameXML windows for merchant, loot, mail, trade, world map,
//! taxi and pet stable over simulator state.
#![cfg(feature = "client-wrath")]

use crate::common::{event_log, panel_fixtures};
use wow_ui_sim::lua_api::WowLuaEnv;

#[path = "wrath_world_trade/action_tooltips.rs"]
mod action_tooltips;
#[path = "wrath_world_trade/arena_registrar.rs"]
mod arena_registrar;
#[path = "wrath_world_trade/battlefield_score.rs"]
mod battlefield_score;
#[path = "wrath_world_trade/event_count.rs"]
mod event_count;
#[path = "wrath_world_trade/loot.rs"]
mod loot;
#[path = "wrath_world_trade/mail.rs"]
mod mail;
#[path = "wrath_world_trade/map.rs"]
mod map;
#[path = "wrath_world_trade/map_quests.rs"]
mod map_quests;
#[path = "wrath_world_trade/merchant.rs"]
mod merchant;
#[path = "wrath_world_trade/quest_tooltips.rs"]
mod quest_tooltips;
#[path = "wrath_world_trade/stable.rs"]
mod stable;
#[path = "wrath_world_trade/tabard.rs"]
mod tabard;
#[path = "wrath_world_trade/taxi.rs"]
mod taxi;
#[path = "wrath_world_trade/tracking.rs"]
mod tracking;
#[path = "wrath_world_trade/trade.rs"]
mod trade;

/// The full Wrath FrameXML with no earlier Lua errors on record.
fn open_env() -> WowLuaEnv {
    let env = panel_fixtures::setup_env();
    panel_fixtures::clear_recorded_lua_errors(&env);
    env
}

/// Items of one kind in the bags.
fn bag_count(env: &WowLuaEnv, item_id: u32) -> i32 {
    let sim = env.state().borrow();
    let stacks = sim
        .bag_items
        .values()
        .filter(|item| item.item_id == item_id);
    stacks.map(|item| item.stack_count).sum()
}

/// Runs one step, then the timer pass that delivers the queued server replies.
fn run_with_replies(env: &WowLuaEnv, step: &str) {
    run(env, step);
    env.process_timers().expect("timer pass");
    run(env, "");
}

/// Runs one step of a flow. A failed assert or any handler error fails it.
fn run(env: &WowLuaEnv, step: &str) {
    env.exec(step).expect("Lua step");
    let errors = panel_fixtures::recorded_lua_errors(env);
    assert!(errors.is_empty(), "Lua errors: {errors:?}");
}
