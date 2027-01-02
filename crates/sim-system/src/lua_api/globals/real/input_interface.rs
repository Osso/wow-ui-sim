//! Input-interface probes backed by profile-specific simulator state.

use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::FromStack;
use crate::lua_bridge::TableBuilder;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
use sim_base::lua_api::globals::real::input_mode;
#[cfg(feature = "client-wowforever")]
use sim_input::InputInterfaceStyle;

fn is_using_gamepad(state: &mut LuaState) -> LuaResult<u32> {
    let is_using_gamepad = {
        let sim = borrow_state(state)?;
        input_mode::is_using_gamepad(&sim)?
    };
    state.push(Val::Bool(is_using_gamepad));
    Ok(1)
}

/// VERIFIED (answer 512): the time since the last mouse input against a timeout, false without
/// mouse input. INFERRED: the timeout is the window that the gamepad query uses.
fn is_using_mouse(state: &mut LuaState) -> LuaResult<u32> {
    let is_using_mouse = {
        let sim = borrow_state(state)?;
        match sim.last_mouse_input_timestamp {
            Some(timestamp) => input_mode::is_within_overlap_window(&sim, timestamp)?,
            None => false,
        }
    };
    state.push(Val::Bool(is_using_mouse));
    Ok(1)
}

fn can_auto_set_gamepad_cursor_control(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = bool::from_stack(state, 1)?;
    let can_auto_set = {
        let sim = borrow_state(state)?;
        let auto_enable = sim
            .cvars
            .get("GamePadCursorAutoEnable")
            .ok_or_else(|| rilua::runtime_error("GamePadCursorAutoEnable CVar is unavailable"))?
            .parse::<u32>()
            .map_err(|_| rilua::runtime_error("GamePadCursorAutoEnable CVar must be an integer"))?;
        input_mode::is_using_gamepad(&sim)? && (!enabled || auto_enable != 0)
    };
    state.push(Val::Bool(can_auto_set));
    Ok(1)
}

fn set_gamepad_cursor_control(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.gamepad_cursor_control_enabled = enabled;
    Ok(0)
}

fn get_gamepad_cursor_control_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.gamepad_cursor_control_enabled;
    state.push(Val::Bool(enabled));
    Ok(1)
}

#[cfg(not(feature = "client-wowforever"))]
fn set_using_gamepad_admin(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = bool::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    let timestamp = sim.cached_clock_ms().wrapping_sub(1);
    sim.last_gamepad_input_timestamp = if !enabled {
        None
    } else {
        Some(if timestamp == 0 { u32::MAX } else { timestamp })
    };
    Ok(0)
}

#[cfg(feature = "client-wowforever")]
fn set_using_gamepad_admin(state: &mut LuaState) -> LuaResult<u32> {
    let style = if bool::from_stack(state, 1)? {
        InputInterfaceStyle::Gamepad
    } else {
        InputInterfaceStyle::Mkb
    };
    crate::c_api::c_input_interface_style::request_style(state, style)?;
    Ok(0)
}

pub fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    #[cfg(feature = "client-wowforever")]
    let builder = crate::c_api::c_swing_timer::register_admin(builder)?;
    builder
        .set_function("SetUsingGamepad", set_using_gamepad_admin)?
        .set_function(
            "GetGamePadCursorControlEnabled",
            get_gamepad_cursor_control_enabled,
        )
}

pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "IsUsingGamepad", is_using_gamepad)?;
    LuaApiMut::register_function(lua, "IsUsingMouse", is_using_mouse)?;
    LuaApiMut::register_function(
        lua,
        "CanAutoSetGamePadCursorControl",
        can_auto_set_gamepad_cursor_control,
    )?;
    LuaApiMut::register_function(lua, "SetGamePadCursorControl", set_gamepad_cursor_control)?;
    LuaApiMut::register_function(
        lua,
        "IsGamePadCursorControlEnabled",
        get_gamepad_cursor_control_enabled,
    )?;
    Ok(())
}
