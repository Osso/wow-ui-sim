//! Client build-identity placeholders of every profile.
//!
//! INFERRED (R88ad.9): the client image selects `IsTestBuild`, not a CVar, server or
//! account. PTR is the test image; the other profiles are release builds (wowless
//! product `build.test`; Wrath has no product). No profile is a debug build.
//! Retire once client build identity becomes modeled state.

use crate::client_profile::{ACTIVE, ClientProfile};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "IsDebugBuild", is_debug_build)?;
    LuaApiMut::register_function(lua, "IsTestBuild", is_test_build)?;
    Ok(())
}

fn is_debug_build(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

fn is_test_build(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(ACTIVE == ClientProfile::Ptr));
    Ok(1)
}
