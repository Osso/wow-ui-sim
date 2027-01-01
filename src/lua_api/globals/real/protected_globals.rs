use crate::lua_api::globals::utility_system_spell;
use rilua::LuaApiMut;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub(crate) use sim_base::lua_api::globals::real::protected_globals::protected_call_refused;
pub(crate) use sim_base::lua_api::globals::real::protected_globals::refuse_tainted_caller;
pub(crate) use sim_base::lua_api::globals::real::protected_globals::refused_inside;
use sim_system::lua_api::globals::real::protected_globals::call_recording_origin;
use sim_system::lua_api::globals::real::protected_globals::guard;
use sim_system::lua_api::globals::real::protected_globals::install_table_security;
use sim_system::lua_api::globals::real::protected_globals::restriction_wrapper_source;

fn securecall_with_origin(state: &mut LuaState) -> LuaResult<u32> {
    call_recording_origin(state, utility_system_spell::securecall)
}

fn securecallfunction_with_origin(state: &mut LuaState) -> LuaResult<u32> {
    call_recording_origin(state, utility_system_spell::securecallfunction)
}

/// Replaces `securecall`/`securecallfunction` with wrappers that record the origin.
fn install_securecall_origin_wrappers(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "securecall", securecall_with_origin)?;
    LuaApiMut::register_function(lua, "securecallfunction", securecallfunction_with_origin)
}

pub(crate) fn install(lua: &mut rilua::Lua) -> crate::Result<()> {
    install_table_security(lua)?;
    LuaApiMut::register_function(lua, "__sim_protected_guard", guard)?;
    lua.exec(&restriction_wrapper_source())?;
    install_securecall_origin_wrappers(lua)?;
    Ok(())
}
