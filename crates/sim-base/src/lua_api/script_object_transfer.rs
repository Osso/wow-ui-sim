//! Project frame references at explicit object-view publication boundaries.

use super::methods::call_function_state;
use super::methods::native_frame_id_from_val;
use super::methods::registry_get;
use super::methods::unpack_id;
use rilua::LuaResult;
use rilua::Val;
use rilua::runtime_error;
use rilua::vm::state::LuaState;

const FORBIDDEN_TABLES: &str = "__wow_forbidden_object_tables";
pub const FORBIDDEN_CONSTRUCTOR: &str = "__wow_forbidden_object_constructor";

pub(crate) fn project_forbidden(state: &mut LuaState, value: Val) -> LuaResult<Val> {
    if native_frame_id_from_val(state, value).is_none()
        || raw_field(state, value, b"__wowUseForbiddenObjectTable") != Val::Bool(true)
    {
        return Ok(value);
    }
    let constructor = registry_get(state, FORBIDDEN_CONSTRUCTOR);
    call_function_state(state, constructor, &[value])
}

pub fn project_created_frame(state: &mut LuaState, parent: Val, frame: Val) -> LuaResult<Val> {
    if project_public(state, parent) == parent {
        return Ok(frame);
    }
    let constructor = registry_get(state, FORBIDDEN_CONSTRUCTOR);
    call_function_state(state, constructor, &[frame])
}

pub fn project_parent_return(state: &mut LuaState, receiver: Val, parent: Val) -> LuaResult<Val> {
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

pub fn project_forbidden_frame(state: &mut LuaState, value: Val) -> LuaResult<Val> {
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

pub fn project_public(state: &mut LuaState, value: Val) -> Val {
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
