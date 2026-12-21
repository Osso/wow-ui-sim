//! Project frame references at explicit object-view publication boundaries.

use super::methods::{
    call_function_state, native_frame_id_from_val, registry_get, registry_set, table_get, unpack_id,
};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

const FORBIDDEN_TABLES: &str = "__wow_forbidden_object_tables";
const FORBIDDEN_CONSTRUCTOR: &str = "__wow_forbidden_object_constructor";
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

pub(crate) fn install(lua: &mut rilua::Lua) -> LuaResult<()> {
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

pub(crate) fn project_forbidden(state: &mut LuaState, value: Val) -> LuaResult<Val> {
    if native_frame_id_from_val(state, value).is_none()
        || raw_field(state, value, b"__wowUseForbiddenObjectTable") != Val::Bool(true)
    {
        return Ok(value);
    }
    let constructor = registry_get(state, FORBIDDEN_CONSTRUCTOR);
    call_function_state(state, constructor, &[value])
}

pub(crate) fn project_created_frame(
    state: &mut LuaState,
    parent: Val,
    frame: Val,
) -> LuaResult<Val> {
    if project_public(state, parent) == parent {
        return Ok(frame);
    }
    let constructor = registry_get(state, FORBIDDEN_CONSTRUCTOR);
    call_function_state(state, constructor, &[frame])
}

pub(crate) fn project_parent_return(
    state: &mut LuaState,
    receiver: Val,
    parent: Val,
) -> LuaResult<Val> {
    project_created_frame(state, receiver, parent)
}

fn raw_field(state: &mut LuaState, value: Val, name: &'static [u8]) -> Val {
    let Val::Table(table) = value else {
        return Val::Nil;
    };
    let key = state.gc.intern_string_static(name);
    state
        .gc
        .tables
        .get(table)
        .map(|entry| entry.get(Val::Str(key), &state.gc.string_arena))
        .unwrap_or(Val::Nil)
}

pub(crate) fn project_forbidden_frame(state: &mut LuaState, value: Val) -> LuaResult<Val> {
    let constructor = registry_get(state, "__wow_forbidden_frame_proxy");
    if !matches!(constructor, Val::Function(_)) {
        return Ok(value);
    }
    let view = call_function_state(state, constructor, &[value])?;
    let (Val::Table(view_table), Some(id)) = (view, native_frame_id_from_val(state, value)) else {
        return Err(runtime_error(
            "forbidden frame projection requires frame tables",
        ));
    };
    let table = state
        .gc
        .tables
        .get_mut(view_table)
        .ok_or_else(|| runtime_error("forbidden frame view has been collected"))?;
    table.set_backing(Some(unpack_id(id)));
    Ok(view)
}

pub(crate) fn project_public(state: &mut LuaState, value: Val) -> Val {
    let public = raw_field(state, value, b"__wowPublicObject");
    if native_frame_id_from_val(state, public).is_none() {
        return value;
    }
    let Val::Table(tables) = registry_get(state, FORBIDDEN_TABLES) else {
        return value;
    };
    let registered = state
        .gc
        .tables
        .get(tables)
        .map(|entries| entries.get(public, &state.gc.string_arena));
    if registered == Some(value) {
        public
    } else {
        value
    }
}
