//! Arena teams of the Wrath client. Consumers: `PVPFrame.lua`, `UnitPopup.lua`, `StaticPopup.lua` and
//! the team commands of `ChatFrame.lua`.

pub mod charter;
mod commands;
pub mod inputs;
pub mod model;
mod queries;
mod registrar;

use super::wrath_spellbook::numeric_argument;
use crate::event::{Event, EventArg};
use crate::lua_api::SimState;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;

pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    queries::register(lua)?;
    commands::register(lua)?;
    registrar::register(lua)
}

/// An integer argument. `usage` is the signature in the error for a value that is no number.
fn integer_argument(state: &LuaState, position: i32, usage: &str) -> LuaResult<i64> {
    numeric_argument(state, position)
        .map(|number| number as i64)
        .ok_or_else(|| plain_usage_error(state, &format!("Usage: {usage}")))
}

fn queue_team_update(sim: &mut SimState) {
    sim.events.push(Event {
        name: "ARENA_TEAM_UPDATE".to_string(),
        args: vec![],
    });
}

/// With `outdated` the window asks for the roster again; without it the roster is there
/// (`PVPFrame.lua:44-52`).
fn queue_roster_update(sim: &mut SimState, outdated: bool) {
    let args = if outdated {
        vec![EventArg::Boolean(true)]
    } else {
        vec![]
    };
    sim.events.push(Event {
        name: "ARENA_TEAM_ROSTER_UPDATE".to_string(),
        args,
    });
}
