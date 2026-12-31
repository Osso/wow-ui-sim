//! Session exit globals (`Quit`, `Logout`, `ForceQuit`, `ForceLogout`).
//!
//! The host owns the window close and the change of the UI. These globals mark simulator
//! state so any Lua path, including Blizzard GameMenu button scripts, can request them.

use crate::lua_api::globals::state_backed_queries::dispatch_named_game_error;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state::SimState;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

fn request_simulator_exit(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.simulator_exit_requested = true;
    Ok(0)
}

/// INFERRED: the server waits as long as the stock `CAMP` popup counts, on every client.
const CAMP_SECONDS: f64 = 20.0;

/// The way from the world to the character selection. The client only asks; the host plays the
/// server, which decides (clean room answer 641). The player stays logged in until the host
/// rebuilds the UI (`WowLuaEnv::service_ui_transition`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum LogoutState {
    #[default]
    None,
    /// The server has not answered yet.
    Requested,
    /// The server accepted the request and waits.
    Camping { seconds_left: f64 },
    /// The server completed the logout: the host leaves the world at its next step.
    Due,
}

/// A server message that the client tells to the UI.
#[derive(Clone, Copy)]
enum ServerAnswer {
    Refused,
    Camping,
    Aborted,
}

impl LogoutState {
    fn after_wait(seconds_left: f64) -> Self {
        if seconds_left > 0.0 {
            Self::Camping { seconds_left }
        } else {
            Self::Due
        }
    }
}

/// The rules of the server, all INFERRED: combat refuses a request and stops the wait, movement
/// stops the wait, a resting player leaves at once.
fn serve_logout(sim: &mut SimState, elapsed: f64) -> Option<ServerAnswer> {
    let in_combat = sim.player.in_combat;
    let (state, answer) = match sim.logout {
        LogoutState::None | LogoutState::Due => return None,
        LogoutState::Requested if in_combat => (LogoutState::None, Some(ServerAnswer::Refused)),
        LogoutState::Requested if sim.player.is_resting => (LogoutState::Due, None),
        // The popup opens now and counts this step too. The wait must not end after it, because
        // the popup calls `CancelLogout` at its end.
        LogoutState::Requested => (
            LogoutState::after_wait(CAMP_SECONDS - elapsed),
            Some(ServerAnswer::Camping),
        ),
        LogoutState::Camping { .. } if in_combat || sim.player.movement.moving => {
            (LogoutState::None, Some(ServerAnswer::Aborted))
        }
        LogoutState::Camping { seconds_left } => {
            (LogoutState::after_wait(seconds_left - elapsed), None)
        }
    };
    sim.logout = state;
    answer
}

/// One step of the server, before the frames get `OnUpdate`.
pub(crate) fn advance_logout(state: &mut LuaState, elapsed: f64) -> LuaResult<()> {
    let answer = serve_logout(&mut *borrow_state_mut(state)?, elapsed);
    match answer {
        None => {}
        Some(ServerAnswer::Refused) => {
            dispatch_named_game_error(state, "LE_GAME_ERR_LOGOUT_FAILED", "ERR_LOGOUT_FAILED")?;
        }
        Some(ServerAnswer::Camping) => fire_named_event_state(state, "PLAYER_CAMPING", &[]),
        Some(ServerAnswer::Aborted) => fire_named_event_state(state, "LOGOUT_CANCEL", &[]),
    }
    Ok(())
}

fn request_logout(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    if sim.logout == LogoutState::None {
        sim.logout = LogoutState::Requested;
    }
    Ok(0)
}

/// INFERRED: the server completes a forced logout at once.
fn force_logout(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.logout = LogoutState::Due;
    Ok(0)
}

pub(crate) fn is_simulator_exit_requested(state: &mut LuaState) -> LuaResult<u32> {
    let requested = borrow_state(state)?.simulator_exit_requested;
    state.push(Val::Bool(requested));
    Ok(1)
}

/// The wait ends at once and without an event. A logout that the server completed stays: the
/// `CAMP` popup calls this at its end.
fn cancel_logout(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    sim.character_services.automatic_boost_type = None;
    if sim.logout != LogoutState::Due {
        sim.logout = LogoutState::None;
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
