//! Supplied frame visibility for the original UIFrameManager.

use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let publish = if crate::client_profile::registers_retail_12_1_models() {
        super::register_namespace_function_from_r88y
    } else {
        super::register_unknown_namespace_function
    };
    publish(
        state,
        "C_FrameManager",
        "GetFrameVisibilityState",
        query_visibility,
    )
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetManagedFrameVisibility", supply_visibility)
}

fn read_frame_type(state: &LuaState) -> LuaResult<usize> {
    match u32::from_stack(state, 1)? {
        // UIFrameManagerDocumentation.lua:52–60.
        frame_type @ (0 | 1) => Ok(frame_type as usize),
        _ => Err(runtime_error("expected a UIFrameType")),
    }
}

fn supply_visibility(state: &mut LuaState) -> LuaResult<u32> {
    let frame_type = read_frame_type(state)?;
    let shown = bool::from_stack(state, 2)?;
    borrow_state_mut(state)?.managed_frame_visibility[frame_type] = shown;
    Ok(0)
}

fn query_visibility(state: &mut LuaState) -> LuaResult<u32> {
    let frame_type = read_frame_type(state)?;
    let shown = borrow_state(state)?.managed_frame_visibility[frame_type];
    state.push(Val::Bool(shown));
    Ok(1)
}
