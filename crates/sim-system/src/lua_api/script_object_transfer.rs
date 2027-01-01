//! Project frame references at explicit object-view publication boundaries.

use super::methods::call_function_state;
use super::methods::native_frame_id_from_val;
use super::methods::registry_get;
use super::methods::registry_set;
use super::methods::table_get;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};
use sim_base::lua_api::script_object_transfer::FORBIDDEN_CONSTRUCTOR;
#[cfg(feature = "forbidden-aspects")]
pub(crate) fn delegate_projection(state: &mut LuaState) -> Val {
    crate::lua_api::script_helpers::new_rust_script_closure(
        state,
        project_delegate_arguments,
        "ProjectForbiddenDelegateArguments",
        Vec::new(),
    )
}

#[cfg(feature = "forbidden-aspects")]
fn project_delegate_arguments(state: &mut LuaState) -> LuaResult<u32> {
    let first = state.base;
    let count = state.top.saturating_sub(first);
    let constructor = registry_get(state, FORBIDDEN_CONSTRUCTOR);
    for index in 0..count {
        let value = state.stack_get(first + index);
        let projected = if native_frame_id_from_val(state, value).is_some() {
            call_function_state(state, constructor, &[value])?
        } else {
            value
        };
        state.push(projected);
    }
    Ok(count as u32)
}

pub fn install(lua: &mut rilua::Lua) -> LuaResult<()> {
    let state = lua.state_mut();
    // Bootstrap captures this before R88y flag-6 routing removes the ordinary global. Evidence: pr46-49-decomp-answers.md, sections R88y.
    let constructor = table_get(state, Val::Table(state.global), "GetForbiddenObjectTable");
    if !matches!(constructor, Val::Function(_)) {
        return Err(runtime_error(
            "GetForbiddenObjectTable is missing during bootstrap",
        ));
    }
    registry_set(state, FORBIDDEN_CONSTRUCTOR, constructor);
    Ok(())
}
