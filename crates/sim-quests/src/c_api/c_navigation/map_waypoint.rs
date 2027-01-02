//! Supplied map-local projections of the current super-tracking route.

use crate::c_api::helpers::read_untainted_signed32_argument;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
pub(crate) use sim_base::c_api::c_navigation::map_waypoint::MapWaypoint;

pub(super) fn query(state: &mut LuaState) -> LuaResult<u32> {
    let map = read_untainted_signed32_argument(
        state,
        1,
        "Usage: local x, y, waypointDescription = C_Navigation.GetNextWaypointForMap(uiMapID)",
    )?;
    let waypoint = borrow_state(state)?
        .super_track
        .map_waypoints
        .get(&map)
        .cloned();
    let Some(waypoint) = waypoint else {
        return Ok(0);
    };
    let text = create_string(state, &waypoint.description);
    state.push(Val::Num(waypoint.x));
    state.push(Val::Num(waypoint.y));
    state.push(text);
    Ok(3)
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetMapNavigationWaypoint", set_waypoint)
}

fn set_waypoint(state: &mut LuaState) -> LuaResult<u32> {
    let map = i32::from_stack(state, 1)?;
    if map <= 0 {
        return Err(runtime_error(
            "SetMapNavigationWaypoint expects a positive map ID",
        ));
    }
    let waypoint = read_waypoint(state)?;
    let mut sim = borrow_state_mut(state)?;
    let waypoints = &mut sim.super_track.map_waypoints;
    if let Some(waypoint) = waypoint {
        waypoints.insert(map, waypoint);
    } else {
        waypoints.remove(&map);
    }
    drop(sim);
    dispatch_event_now(state, "SUPER_TRACKING_PATH_UPDATED", &[])?;
    Ok(0)
}

fn read_waypoint(state: &LuaState) -> LuaResult<Option<MapWaypoint>> {
    if stack_val(state, 2) == Val::Nil {
        return Ok(None);
    }
    let x = f64::from_stack(state, 2)?;
    let y = f64::from_stack(state, 3)?;
    if ![x, y].iter().all(|value| (0.0..=1.0).contains(value)) {
        return Err(runtime_error(
            "SetMapNavigationWaypoint expects normalized coordinates",
        ));
    }
    let description = String::from_stack(state, 4)?;
    Ok(Some(MapWaypoint { x, y, description }))
}
