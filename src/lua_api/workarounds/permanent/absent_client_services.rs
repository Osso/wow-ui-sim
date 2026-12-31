//! Documented client functions that act on a service that the simulator does not have.
//!
//! Evidence: clean-room answers 508-A and 512. Each function changes nothing without its service.

#[cfg(modern_retail_api)]
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(crate) fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "ClearOutage", clear_outage)?;
    LuaApiMut::register_function(
        lua,
        "MouseOverrideCinematicDisable",
        override_cinematic_mouse_lock,
    )?;
    LuaApiMut::register_function(lua, "CanCancelScene", can_cancel_scene)?;
    LuaApiMut::register_function(lua, "CancelScene", cancel_scene)?;
    #[cfg(modern_retail_api)]
    LuaApiMut::register_function(
        lua,
        "SendSubscriptionInterstitialResponse",
        answer_subscription_offer,
    )?;
    LuaApiMut::register_function(lua, "IsUsingFixedTimeStep", is_using_fixed_time_step)?;
    #[cfg(modern_retail_api)]
    super::absent_help_service::register(lua)?;
    Ok(())
}

/// VERIFIED (answer 512): tests a client setting for more than zero. The simulator has no such
/// setting: its frames always use the measured time.
fn is_using_fixed_time_step(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

/// INFERRED: false without a cinematic scene, and `IsInCinematicScene` is always false here. The
/// stock CinematicFrame.lua then leaves the vehicle.
fn can_cancel_scene(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

fn cancel_scene(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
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
#[cfg(modern_retail_api)]
fn answer_subscription_offer(state: &mut LuaState) -> LuaResult<u32> {
    i32::from_stack(state, 1)?;
    Ok(0)
}
