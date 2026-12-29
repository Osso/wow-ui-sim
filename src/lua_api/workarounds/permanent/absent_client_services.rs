//! Documented client functions that act on a service that the simulator does not have.
//!
//! Evidence: clean-room answer 508-A. Each function changes nothing without its service.

use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult};

pub(crate) fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "ClearOutage", clear_outage)?;
    LuaApiMut::register_function(
        lua,
        "MouseOverrideCinematicDisable",
        override_cinematic_mouse_lock,
    )?;
    LuaApiMut::register_function(
        lua,
        "SendSubscriptionInterstitialResponse",
        answer_subscription_offer,
    )?;
    Ok(())
}

/// No Battle.net connection, so no outage notice exists.
fn clear_outage(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

/// The native override lets the mouse work while a cinematic disables it. No movie or scene of the
/// simulator disables the mouse.
fn override_cinematic_mouse_lock(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

/// VERIFIED: the client reads the response and sends nothing when no offer of the server waits.
fn answer_subscription_offer(state: &mut LuaState) -> LuaResult<u32> {
    i32::from_stack(state, 1)?;
    Ok(0)
}
