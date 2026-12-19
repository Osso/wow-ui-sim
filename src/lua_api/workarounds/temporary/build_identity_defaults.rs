//! Client build-identity placeholders for profiles without a modeled producer.
//!
//! Retail's `IsTestBuild` comes from the modeled glue-state producer. PTR and
//! Forever use the wowless product `build.test` values (`wowt`: true, `wowf`:
//! false). Retail and Forever are release/diagnostic builds, not debug builds.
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
    let test_build = matches!(
        ACTIVE,
        ClientProfile::Ptr
            | ClientProfile::Wrath
            | ClientProfile::Mists
            | ClientProfile::Era
            | ClientProfile::Anniversary
    );
    state.push(Val::Bool(test_build));
    Ok(1)
}
