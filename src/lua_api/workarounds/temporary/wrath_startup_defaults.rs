//! Wrath-only defaults for unmodeled legacy startup domains.
//! Retire each default when its named backing system can supply the value.

use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(crate) fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetNumMapOverlays", empty_map_overlay_count)?;
    LuaApiMut::register_function(lua, "GetNumMapDebugObjects", empty_map_debug_object_count)?;
    LuaApiMut::register_function(lua, "GetNumDungeonMapLevels", empty_dungeon_map_level_count)?;
    LuaApiMut::register_function(lua, "HasDebugZoneMap", has_debug_zone_map)?;
    LuaApiMut::register_function(
        lua,
        "IsPlayerResolutionAvailable",
        is_player_resolution_available,
    )?;
    register_unmodeled_map_positions(lua)?;
    Ok(())
}

// Missing system: battleground map units and flags, death release point and the
// Wintergrasp schedule. No battleground means zero counts and (0, 0), which the
// world map hides. Retire when a battleground or zone-event model supplies them.
fn register_unmodeled_map_positions(lua: &mut rilua::Lua) -> crate::Result<()> {
    for name in [
        "GetNumBattlefieldFlagPositions",
        "GetNumBattlefieldPositions",
        "GetNumBattlefieldVehicles",
    ] {
        LuaApiMut::register_function(lua, name, empty_map_overlay_count)?;
    }
    for name in [
        "GetBattlefieldFlagPosition",
        "GetBattlefieldPosition",
        "GetDeathReleasePosition",
    ] {
        LuaApiMut::register_function(lua, name, hidden_map_position)?;
    }
    LuaApiMut::register_function(lua, "GetWintergraspWaitTime", no_wintergrasp_time)?;
    Ok(())
}

fn hidden_map_position(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(0.0));
    state.push(Val::Num(0.0));
    Ok(2)
}

fn no_wintergrasp_time(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Nil);
    Ok(1)
}

// Missing system: legacy discovered-map overlay catalog. No supplied overlays
// means zero; retire when a map-overlay model owns count and records together.
fn empty_map_overlay_count(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(0.0));
    Ok(1)
}

// Missing system: map debug objects. No supplied catalog means zero objects;
// retire when that model owns the count and corresponding debug-object records.
fn empty_map_debug_object_count(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(0.0));
    Ok(1)
}

// Missing system: selected-map dungeon-floor catalog. Unsupplied floors mean
// zero, never a total inferred from the selected-floor scalar. Retire when a
// supplied floor catalog owns both records and count.
fn empty_dungeon_map_level_count(state: &mut LuaState) -> LuaResult<u32> {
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

// AuraInfo has no consolidation policy/input. INFERRED opt-out until that
// input is modeled; the native absent flag is nil, never boolean false.
pub(crate) fn push_unmodeled_aura_consolidation(state: &mut LuaState) {
    state.push(Val::Nil);
}

// Missing equipped-item catalog metadata cannot establish a weapon; retire
// this policy when item classification covers the supplied equipped identity.
pub(crate) fn unknown_offhand_is_weapon() -> bool {
    false
}
