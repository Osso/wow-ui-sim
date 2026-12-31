//! State-backed action-bar transition globals consumed by `Blizzard_ActionBar/Shared/MultiActionBars.lua`,
//! `Shared/StanceBar.lua`, and `Shared/VehicleLeaveButton.lua`.
//!
//! Globals registered:
//!
//! - `ActionBarBusy()` → `state.action_bar_state.busy` — true while a
//!   status-tracking-bar fade or page change is mid-animation.
//! - `ActionBarController_GetCurrentActionBarState()` →
//!   `state.action_bar_state.current_state`, with skinned override/vehicle
//!   state inferred from the backing action-bar flags — `LE_ACTIONBAR_STATE_MAIN`
//!   (1) or `LE_ACTIONBAR_STATE_OVERRIDE` (2).
//!
//! The `LE_ACTIONBAR_STATE_*` constants are seeded as global numbers in
//! `globals/strings/string_data/game_enums.rs`, so callers can compare
//! results directly without further wiring here.

use crate::lua_api::SimState;
#[cfg(modern_retail_api)]
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

fn action_bar_busy(state: &mut LuaState) -> LuaResult<u32> {
    let busy = borrow_state(state)?.action_bar_state.busy;
    state.push(Val::Bool(busy));
    Ok(1)
}

fn action_bar_controller_get_current_action_bar_state(state: &mut LuaState) -> LuaResult<u32> {
    let current = {
        let sim = borrow_state(state)?;
        current_action_bar_state(&sim)
    };
    state.push(Val::Num(current as f64));
    Ok(1)
}

fn current_action_bar_state(state: &SimState) -> i32 {
    let skinned_override_active = state.has_override_action_bar
        && state
            .override_bar_skin
            .map(|skin| skin != 0)
            .unwrap_or(false);
    let skinned_vehicle_active = state.has_vehicle_action_bar
        && state
            .player
            .vehicle_skin
            .as_deref()
            .map(|skin| !skin.is_empty())
            .unwrap_or(false);
    if skinned_override_active || skinned_vehicle_active {
        2
    } else {
        state.action_bar_state.current_state
    }
}

// INFERRED (R88h110): the registered enableMultiActionBars CVar persists the
// seven indexed Booleans consumed by Camelot ActionBars.lua:9–49. Native
// storage and notification timing were not established.
#[cfg(not(feature = "client-wrath"))]
const MULTIBAR_CVAR: &str = "enableMultiActionBars";

#[cfg(not(feature = "client-wrath"))]
fn toggle_mask(state: &LuaState) -> LuaResult<u32> {
    Ok(borrow_state(state)?
        .cvars
        .get(MULTIBAR_CVAR)
        .and_then(|value| value.parse().ok())
        .unwrap_or(0))
}

#[cfg(not(feature = "client-wrath"))]
fn get_action_bar_toggles(state: &mut LuaState) -> LuaResult<u32> {
    let mask = toggle_mask(state)?;
    for index in 0..7 {
        state.push(Val::Bool(mask & (1 << index) != 0));
    }
    Ok(7)
}

/// VERIFIED (answer 543): it only asks, so it changes no setting. The answer is false when the bar
/// is already on; otherwise the event comes before the function returns.
#[cfg(modern_retail_api)]
fn request_bottom_left_action_bar(state: &mut LuaState) -> LuaResult<u32> {
    let requested = toggle_mask(state)? & 1 == 0;
    if requested {
        dispatch_event_now(state, "ACTIONBAR_SHOW_BOTTOMLEFT", &[])?;
    }
    state.push(Val::Bool(requested));
    Ok(1)
}

#[cfg(not(feature = "client-wrath"))]
fn set_action_bar_toggles(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::stack_val;
    let mut mask = 0u32;
    for index in 0..7 {
        if let Val::Bool(true) = stack_val(state, index + 1) {
            mask |= 1 << index;
        }
    }
    borrow_state(state)?
        .cvars
        .set(MULTIBAR_CVAR, &mask.to_string());
    let update = LuaApiMut::get_global_val(state, "MultiActionBar_Update");
    if matches!(update, Val::Function(_)) {
        crate::lua_api::script_helpers::protected_call_state(state, update, &[])
            .map_err(|error| rilua::runtime_error(format!("MultiActionBar_Update: {error}")))?;
    }
    Ok(0)
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(not(feature = "client-wrath"))]
    {
        LuaApiMut::register_function(lua, "GetActionBarToggles", get_action_bar_toggles)?;
        LuaApiMut::register_function(lua, "SetActionBarToggles", set_action_bar_toggles)?;
    }
    #[cfg(modern_retail_api)]
    LuaApiMut::register_function(
        lua,
        "RequestBottomLeftActionBar",
        request_bottom_left_action_bar,
    )?;
    LuaApiMut::register_function(lua, "ActionBarBusy", action_bar_busy)?;
    LuaApiMut::register_function(
        lua,
        "ActionBarController_GetCurrentActionBarState",
        action_bar_controller_get_current_action_bar_state,
    )?;
    Ok(())
}
