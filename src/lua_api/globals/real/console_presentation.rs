//! Console presentation model; initial font height is from the original saved-variable default.

use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, call_function_state};
use crate::lua_bridge::FromStack;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_bridge::TableBuilder;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

pub(crate) const INITIAL_FONT_HEIGHT: f64 = 14.0;

pub(crate) fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "ConsoleGetColorFromType", color_from_type)?;
    LuaApiMut::register_function(lua, "ConsoleGetFontHeight", font_height)?;
    LuaApiMut::register_function(lua, "ConsoleSetFontHeight", set_font_height)?;
    // Retail and Forever ConsoleDocumentation.lua:43,101.
    use crate::client_profile::ACTIVE;
    if ACTIVE.shares_retail_12_api() {
        LuaApiMut::register_function(lua, "ConsoleEcho", crate::c_api::c_console::echo)?;
        LuaApiMut::register_function(lua, "ConsoleExec", crate::c_api::c_console::execute_cvar)?;
        LuaApiMut::register_function(
            lua,
            "ConsolePrintAllMatchingCommands",
            crate::c_api::c_console::print_matching_commands,
        )?;
    }
    Ok(())
}

fn font_height(state: &mut LuaState) -> LuaResult<u32> {
    let height = borrow_state(state)?.console_font_height;
    state.push(Val::Num(height));
    Ok(1)
}

fn set_font_height(state: &mut LuaState) -> LuaResult<u32> {
    let height = f64::from_stack(state, 1)?;
    if !height.is_finite() || height <= 2.0 {
        return Err(runtime_error(
            "ConsoleSetFontHeight: expected height greater than 2",
        ));
    }
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let changed = sim.console_font_height != height;
        sim.console_font_height = height;
        changed
    };
    if changed {
        dispatch_event_now(state, "CONSOLE_FONT_SIZE_CHANGED", &[])?;
    }
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetConsoleColor", set_console_color)
}

fn color_from_type(state: &mut LuaState) -> LuaResult<u32> {
    let color_type = u32::from_stack(state, 1)?;
    // Retain the previous simulator's neutral color for unsupplied types.
    let channels = borrow_state(state)?
        .console_colors
        .get(&color_type)
        .copied()
        .unwrap_or([1.0; 3]);
    let factory = crate::c_api::global_val(state, "CreateColor");
    let color = call_function_state(state, factory, &channels.map(Val::Num))?;
    state.push(color);
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_console_color(state: &mut LuaState) -> LuaResult<u32> {
    let color_type = u32::from_stack(state, 1)?;
    let channels = [
        f64::from_stack(state, 2)?,
        f64::from_stack(state, 3)?,
        f64::from_stack(state, 4)?,
    ];
    if channels
        .iter()
        .any(|channel| !(0.0..=1.0).contains(channel))
    {
        return Err(runtime_error(
            "SetConsoleColor: RGB channels must be between zero and one",
        ));
    }
    borrow_state_mut(state)?
        .console_colors
        .insert(color_type, channels);
    dispatch_event_now(state, "CONSOLE_COLORS_CHANGED", &[])?;
    Ok(0)
}
