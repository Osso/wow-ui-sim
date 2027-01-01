//! Wrath-only defaults for unmodeled legacy startup domains.
//! Retire each default when its named backing system can supply the value.

use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(crate) fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetNumMapDebugObjects", empty_count)?;
    LuaApiMut::register_function(lua, "HasDebugZoneMap", has_debug_zone_map)?;
    LuaApiMut::register_function(
        lua,
        "IsPlayerResolutionAvailable",
        is_player_resolution_available,
    )?;
    Ok(())
}

// Missing system: map debug objects. No supplied catalog means zero; retire when a
// model owns the count and its records.
fn empty_count(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(0.0));
    Ok(1)
}

// Missing system: debug-zone map tiles/capability. Retire when that model owns
// availability. User-approved temporary policy: false, not native capability.
fn has_debug_zone_map(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

// Missing system: player-texture-resolution capability. Retire when its supplied
// model owns availability. User-approved true preserves the control's normal
// enabled state; it does not assert native hardware/rendering support.
fn is_player_resolution_available(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(true));
    Ok(1)
}
