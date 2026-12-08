//! Runtime debug queries backed by rilua call state.

use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetCallstackHeight", get_callstack_height)?;
    // Retail and Forever FrameScriptDocumentation.lua:189–195, 480–487.
    LuaApiMut::register_function(lua, "GetErrorCallstackHeight", read_error_callstack_height)?;
    LuaApiMut::register_function(lua, "SetErrorCallstackHeight", set_error_callstack_height)
}

fn get_callstack_height(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(state.ci as f64));
    Ok(1)
}

fn read_error_callstack_height(state: &mut LuaState) -> LuaResult<u32> {
    let height = borrow_state(state)?.error_callstack_height;
    state.push(height.map_or(Val::Nil, Val::Num));
    Ok(1)
}

fn set_error_callstack_height(state: &mut LuaState) -> LuaResult<u32> {
    let height = Option::<f64>::from_stack(state, 1)?;
    borrow_state_mut(state)?.error_callstack_height = height;
    Ok(0)
}
