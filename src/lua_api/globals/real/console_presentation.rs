//! Console presentation model; initial font height is from the original saved-variable default.

use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

pub(crate) const INITIAL_FONT_HEIGHT: f64 = 14.0;

pub(crate) fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "ConsoleGetFontHeight", font_height)?;
    LuaApiMut::register_function(lua, "ConsoleSetFontHeight", set_font_height)?;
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
