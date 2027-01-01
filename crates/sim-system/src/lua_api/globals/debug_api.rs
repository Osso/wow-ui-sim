//! Legacy global profiling helpers.

use crate::lua_api::methods::borrow_state;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

fn debug_profile_start(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

fn debug_profile_stop(state: &mut LuaState) -> LuaResult<u32> {
    let elapsed_ms = borrow_state(state)?.start_time.elapsed().as_secs_f64() * 1000.0;
    state.push(Val::Num(elapsed_ms));
    Ok(1)
}

/// The texture inspector of Blizzard_DebugTools calls it with an atlas name. The modern clients check
/// the name; their further effect is UNKNOWN. Mists reads nothing (clean-room 549).
#[cfg(modern_retail_api)]
fn handle_atlas_member_command(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: HandleAtlasMemberCommand(atlas)";
    super::real::stdlib_arguments::required_text(state, 1, usage)?;
    Ok(0)
}

#[cfg(classic_client_api)]
fn handle_atlas_member_command(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "debugprofilestart", debug_profile_start)?;
    LuaApiMut::register_function(lua, "debugprofilestop", debug_profile_stop)?;
    #[cfg(not(feature = "client-wrath"))]
    LuaApiMut::register_function(lua, "HandleAtlasMemberCommand", handle_atlas_member_command)?;
    #[cfg(not(feature = "client-wrath"))]
    crate::c_api::c_debug::register(lua.state_mut())?;
    #[cfg(feature = "client-wrath")]
    crate::c_api::wrath_debug_window::register(lua.state_mut())?;
    Ok(())
}
