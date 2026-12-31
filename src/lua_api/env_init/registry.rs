//! Registry table initialisation and script-error reporter setup.

use crate::lua_api::frame::methods::widgets::texture_file_size;
use crate::lua_api::methods::{registry_set, registry_table_or_create};
use crate::lua_api::script_helpers::{ERROR_WRAPPER_KEY, call_global_error_handler};
use rilua::LuaApiMut;
use std::cell::RefCell;
use std::rc::Rc;

use super::super::state::SimState;

/// Set up registry tables for event dispatch and taint fallback.
pub(super) fn init_registry_tables(
    lua: &mut rilua::Lua,
    state: &Rc<RefCell<SimState>>,
) -> crate::Result<()> {
    let lua_state = lua.state_mut();
    let _ = state;
    let _ = registry_table_or_create(lua_state, "__addon_names");
    let _ = registry_table_or_create(lua_state, "__addon_timing");
    let _ = registry_table_or_create(lua_state, "__event_individual");
    let _ = registry_table_or_create(lua_state, "__event_all");
    let _ = registry_table_or_create(lua_state, "__scripts");
    let _ = registry_table_or_create(lua_state, "__on_update_scripts");
    let _ = registry_table_or_create(lua_state, "__on_post_update_scripts");
    let _ = registry_table_or_create(lua_state, "__rilua_frame_envs");
    let _ = registry_table_or_create(lua_state, "__rilua_frame_fields");
    // Generated script wrappers capture this reporter through the ordinary
    // environment so secure chunks do not need `debug` in their own environment.
    register_script_error_reporter(lua_state);
    lua_state.callback_error_reporter = Some(report_callback_error);
    register_chained_script_builder(lua_state);
    register_registry_function(
        lua_state,
        "__wow_hooked_function",
        super::hooked_function::build_hooked_function,
    );
    register_registry_function(lua_state, "__wow_texture_file_size", texture_file_size);
    register_registry_function(lua_state, ERROR_WRAPPER_KEY, call_global_error_handler);
    super::super::on_update::register(lua_state, state)
}

/// rilua's `secureexecuterange` hands each callback error to this function.
/// The client raises it as a warning; the error handler is not called.
fn report_callback_error(state: &mut rilua::vm::state::LuaState, error: rilua::Val) {
    let message = crate::lua_api::script_helpers::message_text(state, error);
    crate::lua_api::warnings::report_callback_warning_state(state, message);
}

fn register_chained_script_builder(state: &mut rilua::vm::state::LuaState) {
    fn chain_scripts(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<u32> {
        let first = state.stack_get(state.base);
        let second = state.stack_get(state.base + 1);
        let handler =
            crate::lua_api::script_helpers::build_chained_script_handler(state, first, second);
        state.push(handler);
        Ok(1)
    }

    register_registry_function(state, "__wow_chain_scripts", chain_scripts);
}

fn register_registry_function(
    state: &mut rilua::vm::state::LuaState,
    name: &'static str,
    function: rilua::vm::closure::RustFn,
) {
    use rilua::vm::closure::{Closure, RustClosure};

    let closure = Closure::Rust(RustClosure::new(function, name));
    let closure_ref = state.gc.alloc_closure(closure);
    registry_set(state, name, rilua::Val::Function(closure_ref));
}

fn register_script_error_reporter(state: &mut rilua::vm::state::LuaState) {
    fn report_script_error(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<u32> {
        let msg = match state.stack_get(state.base) {
            rilua::Val::Str(s) => state
                .gc
                .string_arena
                .get(s)
                .map(|ls| String::from_utf8_lossy(ls.data()).to_string())
                .unwrap_or_default(),
            other => format!("{other:?}"),
        };
        crate::lua_api::script_helpers::call_error_handler_state(state, &msg);
        Ok(0)
    }

    register_registry_function(state, "__report_script_error", report_script_error);
}
