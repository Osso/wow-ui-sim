//! Host-platform identity for `IsLinuxClient`.
//!
//! The native WoW client has no Linux build, so no native value exists to
//! model. Report the simulator host OS so callers see this Linux process.

use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "IsLinuxClient", is_linux_client)?;
    Ok(())
}

fn is_linux_client(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(cfg!(target_os = "linux")));
    Ok(1)
}
