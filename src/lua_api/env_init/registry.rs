//! Registry table initialisation and script-error reporter setup.

use crate::lua_api::frame::methods::widgets::texture_file_size;
use crate::lua_api::methods::registry_table_or_create;
use crate::lua_api::script_helpers::{ERROR_WRAPPER_KEY, call_global_error_handler};
use rilua::LuaApiMut;
use sim_system::lua_api::env_init::registry::register_chained_script_builder;
use sim_system::lua_api::env_init::registry::register_registry_function;
use sim_system::lua_api::env_init::registry::register_script_error_reporter;
use sim_system::lua_api::env_init::registry::report_callback_error;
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
