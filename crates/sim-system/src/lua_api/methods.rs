use super::env::WowLuaAppData;
use crate::widget::WidgetType;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};
pub use sim_base::lua_api::methods::borrow_state;
pub use sim_base::lua_api::methods::borrow_state_mut;
pub use sim_base::lua_api::methods::call_function_state;
pub use sim_base::lua_api::methods::call_function_state_multi;
pub use sim_base::lua_api::methods::create_string;
pub use sim_base::lua_api::methods::create_string_bytes;
pub use sim_base::lua_api::methods::create_string_static;
pub use sim_base::lua_api::methods::create_table;
pub use sim_base::lua_api::methods::create_table_with_capacity;
pub use sim_base::lua_api::methods::create_table_with_fields;
pub use sim_base::lua_api::methods::extract_frame_id;
pub(crate) use sim_base::lua_api::methods::extract_frame_slot_zero_id;
pub use sim_base::lua_api::methods::frame_id_from_stack;
pub use sim_base::lua_api::methods::frame_ref;
use sim_base::lua_api::methods::frame_ref_cache;
pub use sim_base::lua_api::methods::native_frame_id_from_val;
pub use sim_base::lua_api::methods::registry_get;
pub use sim_base::lua_api::methods::registry_set;
pub use sim_base::lua_api::methods::registry_table_or_create;
pub use sim_base::lua_api::methods::state_handle;
pub use sim_base::lua_api::methods::table_get;
#[cfg(not(feature = "client-wrath"))]
pub(super) use sim_base::lua_api::methods::table_get_num;
pub use sim_base::lua_api::methods::table_get_static;
pub use sim_base::lua_api::methods::table_set;
pub(crate) use sim_base::lua_api::methods::table_set_num;
pub use sim_base::lua_api::methods::table_set_static;
pub use sim_base::lua_api::methods::val_to_string;
use std::rc::Rc;

pub mod frame_fields;
pub mod frame_metatable;
pub use frame_fields::get_or_create_frame_fields;
use frame_metatable::MethodSet;
use frame_metatable::frame_metatable;

/// Clone the owning rilua cell from app_data for runtime loader helpers.
pub fn borrow_lua(state: &LuaState) -> LuaResult<Rc<std::cell::RefCell<rilua::Lua>>> {
    let app = state
        .app_data::<WowLuaAppData>()
        .ok_or_else(|| runtime_error("missing WowLuaAppData"))?;
    app.lua
        .as_ref()
        .cloned()
        .ok_or_else(|| runtime_error("missing WowLuaEnv lua handle"))
}

pub fn get_frame_env_for_debug(state: &mut LuaState) -> LuaResult<u32> {
    let frame_id = frame_id_from_stack(state, 1)?;
    let fields = get_or_create_frame_fields(state, frame_id);
    let env = create_table(state);
    if let Val::Table(env_ref) = env {
        if let Some(table) = state.gc.tables.get_mut(env_ref) {
            let _ = table.raw_set(Val::Num(1.0), fields, &state.gc.string_arena);
        }
        state.gc.barrier_back(env_ref);
    }
    state.push(env);
    Ok(1)
}

/// Publish the frame-ref cache under the legacy debug alias.
pub fn publish_frame_ref_cache_alias(state: &mut LuaState) {
    let cache = frame_ref_cache(state);
    registry_set(state, "__frame_refs", Val::Table(cache));
}

/// Resolve the same cached metatable as a widget instance, without creating one.
pub(crate) fn widget_metatable(state: &mut LuaState, widget_type: WidgetType) -> LuaResult<Val> {
    let Val::Table(base) = registry_get(state, "__rilua_frame_mt") else {
        return Err(runtime_error("frame metatable is not initialized"));
    };
    frame_metatable(state, base, MethodSet::of_type(widget_type)?)
}

// ── Function calling ────────────────────────────────────────────────

/// Call a Lua function stored as a Val with the given arguments.
///
/// Wraps `rilua::Lua::call_function` for use in frame method dispatch.
/// Returns the first return value, or Val::Nil if no returns.
pub fn call_function(lua: &mut rilua::Lua, func: Val, args: &[Val]) -> LuaResult<Val> {
    let Val::Function(func_ref) = func else {
        return Err(runtime_error("expected function"));
    };
    let results = call_function_state_multi(lua.state_mut(), Val::Function(func_ref), args)?;
    Ok(results.into_iter().next().unwrap_or(Val::Nil))
}

/// Call a Lua function with error handling (pcall semantics).
///
/// Returns the results on success, or logs the error and returns an empty vec on failure.
pub fn pcall_function(lua: &mut rilua::Lua, func: Val, args: &[Val]) -> Vec<Val> {
    let Val::Function(func_ref) = func else {
        return vec![];
    };
    let func_handle = rilua::Function::from_gc_ref(func_ref);
    match lua.call_function(&func_handle, args) {
        Ok(results) => results,
        Err(e) => {
            super::script_helpers::call_error_handler(lua, &e.to_string());
            vec![]
        }
    }
}
