//! WoW taint integration for rilua.

use rilua::LuaApiMut;
pub(crate) use sim_base::lua_api::taint::MACRO_TAINT;
pub(crate) use sim_base::lua_api::taint::clear_active_stack_taint;
pub(crate) use sim_base::lua_api::taint::current_stack_taint;
pub(crate) use sim_base::lua_api::taint::is_active_stack_tainted;
pub(crate) use sim_base::lua_api::taint::keep_frame_taint;
pub(crate) use sim_base::lua_api::taint::restore_active_stack_taint;
pub(crate) use sim_base::lua_api::taint::runtime_error_with_taint;
pub use sim_base::lua_api::taint::stamp_addon_taint_state;

/// Enable taint tracking on the rilua state.
pub fn enable_taint_mode(lua: &mut rilua::Lua) {
    lua.state_mut().taint_mode = true;
}
