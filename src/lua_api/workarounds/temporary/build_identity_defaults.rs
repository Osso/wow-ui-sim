//! Client build-identity placeholders for profiles without a modeled producer.
//!
//! Retail's `IsTestBuild` comes from the modeled glue-state producer. Other
//! profiles use wowless product `build.test` values: only the PTR (`wowt`) is a
//! test build. Wrath has no product; it is a release build. No profile is a
//! debug build.
//! Retire once client build identity becomes modeled state.

use crate::client_profile::{ACTIVE, ClientProfile};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "IsDebugBuild", is_debug_build)?;
    if ACTIVE != ClientProfile::Retail {
        LuaApiMut::register_function(lua, "IsTestBuild", is_test_build)?;
    }
    Ok(())
}

fn is_debug_build(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

fn is_test_build(state: &mut LuaState) -> LuaResult<u32> {
    let test_build = ACTIVE == ClientProfile::Ptr;
    state.push(Val::Bool(test_build));
    Ok(1)
}
