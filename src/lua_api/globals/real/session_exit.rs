//! Session exit globals (`Quit`, `Logout`, `ForceQuit`, `ForceLogout`).
//!
//! The host owns the window close and the change of the UI. These globals mark simulator
//! state so any Lua path, including Blizzard GameMenu button scripts, can request them.

use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::script_helpers::fire_named_event_state;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

fn request_simulator_exit(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.simulator_exit_requested = true;
    Ok(0)
}

/// Seconds of the stock `CAMP` dialog. INFERRED: the same wait on every client.
const CAMP_SECONDS: f64 = 20.0;

/// The way from the world to the character selection. The player stays logged in until the
/// host rebuilds the UI (`WowLuaEnv::service_ui_transition`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum LogoutState {
    #[default]
    None,
    /// The player sits down; `CancelLogout` stops it.
    Camping { seconds_left: f64 },
    /// The host leaves the world at its next step.
    Due,
}

impl LogoutState {
    pub(crate) fn advance(&mut self, elapsed: f64) {
        if let Self::Camping { seconds_left } = *self {
            let seconds_left = seconds_left - elapsed;
            *self = if seconds_left > 0.0 {
                Self::Camping { seconds_left }
            } else {
                Self::Due
            };
        }
    }
}

/// INFERRED: a resting player leaves at once; another one waits after `PLAYER_CAMPING`.
fn request_logout(state: &mut LuaState) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        if sim.logout != LogoutState::None {
            return Ok(0);
        }
        if sim.player.is_resting {
            sim.logout = LogoutState::Due;
            return Ok(0);
        }
        sim.logout = LogoutState::Camping {
            seconds_left: CAMP_SECONDS,
        };
    }
    fire_named_event_state(state, "PLAYER_CAMPING", &[]);
    Ok(0)
}

fn force_logout(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.logout = LogoutState::Due;
    Ok(0)
}

pub(crate) fn is_simulator_exit_requested(state: &mut LuaState) -> LuaResult<u32> {
    let requested = borrow_state(state)?.simulator_exit_requested;
    state.push(Val::Bool(requested));
    Ok(1)
}

/// INFERRED: `LOGOUT_CANCEL` comes only when a wait was stopped. Its stock handler calls
/// `CancelLogout` again.
fn cancel_logout(state: &mut LuaState) -> LuaResult<u32> {
    let was_camping = {
        let mut sim = borrow_state_mut(state)?;
        sim.character_services.automatic_boost_type = None;
        let was_camping = matches!(sim.logout, LogoutState::Camping { .. });
        if was_camping {
            sim.logout = LogoutState::None;
        }
        was_camping
    };
    if was_camping {
        fire_named_event_state(state, "LOGOUT_CANCEL", &[]);
    }
    Ok(0)
}

pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "Quit", request_simulator_exit)?;
    LuaApiMut::register_function(lua, "QuitGame", request_simulator_exit)?;
    LuaApiMut::register_function(lua, "ForceQuit", request_simulator_exit)?;
    LuaApiMut::register_function(lua, "Logout", request_logout)?;
    LuaApiMut::register_function(lua, "ForceLogout", force_logout)?;
    LuaApiMut::register_function(lua, "CancelLogout", cancel_logout)
}
