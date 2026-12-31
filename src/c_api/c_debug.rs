//! `C_Debug` without debug data: the public client reads no map objects, moves nobody and opens no
//! menu (clean-room 549). Contract: `docs/specs/c-debug.md`.

use super::helpers::{push_false, register_methods};
use super::number_argument::{NumberKind, read_usage_number};
use crate::lua_api::methods::create_table;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_Debug",
        &[
            ("GetMapDebugObjects", get_map_debug_objects),
            ("GetAllPortLocsForMap", get_all_port_locs_for_map),
            ("TeleportToMapDebugObject", teleport_to_map_debug_object),
            ("TeleportToMapLocation", teleport_to_map_location),
            ("ToggleWindDebugMenu", |_| Ok(0)),
            // INFERRED (clean-room answer 651i): false in the public client.
            ("DashboardIsEnabled", push_false::<()>),
        ],
    )
}

fn get_map_debug_objects(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: local mapDebugObjects = C_Debug.GetMapDebugObjects(uiMapID)";
    read_usage_number(state, 1, NumberKind::Int32, usage)?;
    let objects = create_table(state);
    state.push(objects);
    Ok(1)
}

fn get_all_port_locs_for_map(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: local debugPortLocInfos = C_Debug.GetAllPortLocsForMap(uiMapID)";
    read_usage_number(state, 1, NumberKind::Int32, usage)?;
    Ok(0)
}

fn teleport_to_map_debug_object(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: C_Debug.TeleportToMapDebugObject(debugObjectIndex)";
    read_usage_number(state, 1, NumberKind::Int32, usage)?;
    Ok(0)
}

fn teleport_to_map_location(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: local success = C_Debug.TeleportToMapLocation(uiMapID, mapX, mapY)";
    read_usage_number(state, 1, NumberKind::Int32, usage)?;
    read_usage_number(state, 2, NumberKind::Float, usage)?;
    read_usage_number(state, 3, NumberKind::Float, usage)?;
    state.push(Val::Bool(false));
    Ok(1)
}
