//! Temporary answers for two login queries of `Blizzard_GlueXML/Classic`.
//!
//! The missing systems are the account settings: the native source of both values is UNKNOWN
//! (clean-room answer 160, points 7 and 9). Both answers are INFERRED.

use crate::lua_bridge::IntoStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult};

pub(crate) fn apply_bootstrap(lua: &mut rilua::Lua) -> crate::Result<()> {
    if !crate::client_profile::ACTIVE.has_classic_glue() {
        return Ok(());
    }
    LuaApiMut::register_function(lua, "IsNavBarEnabled", is_nav_bar_enabled)?;
    LuaApiMut::register_function(
        lua,
        "IsWowTokenLimitedModeEnabled",
        is_wow_token_limited_mode_enabled,
    )?;
    Ok(())
}

fn is_nav_bar_enabled(state: &mut LuaState) -> LuaResult<u32> {
    true.into_stack(state)
}

fn is_wow_token_limited_mode_enabled(state: &mut LuaState) -> LuaResult<u32> {
    false.into_stack(state)
}
