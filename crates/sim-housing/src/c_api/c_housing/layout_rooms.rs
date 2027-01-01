//! Rooms of the open house layout: remove, rotate, and the drag of the view.
//!
//! Evidence: clean-room answer 578. A removal and a rotation only send a request; the reply
//! changes the layout. The drag of the view is local and has no event.

use super::editing_input::{LayoutRequest, editor_mode_is};
use super::editor::MODE_LAYOUT;
use super::layout::clear_room_selection;
use super::service_requests::{Reply, request_reply};
use crate::c_api::helpers::ensure_namespace;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val};
pub(super) use sim_base::c_api::c_housing::layout_rooms::RoomChange;

/// VERIFIED: a room with fewer connections does not turn.
const CONNECTIONS_TO_ROTATE: u32 = 2;
const QUARTER_TURNS: u8 = 4;

pub fn register(state: &mut LuaState) -> LuaResult<()> {
    let functions: &[(&str, RustFn)] = &[
        ("IsBaseRoom", is_base_room),
        ("RemoveRoom", remove_room),
        ("RotateRoom", rotate_room),
        ("StartDrag", start_view_drag),
        ("StopDrag", stop_view_drag),
    ];
    let namespace = ensure_namespace(state, "C_HousingLayout")?;
    for &(name, function) in functions {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

fn is_base_room(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    let is_base = borrow_state(state)?.housing.is_base_room(&guid);
    state.push(Val::Bool(is_base));
    Ok(1)
}

fn submit(state: &mut LuaState, request: LayoutRequest, change: RoomChange) -> LuaResult<u32> {
    borrow_state_mut(state)?
        .housing
        .editing_input
        .layout_requests
        .push(request);
    request_reply(state, Reply::Room(change))
}

fn remove_room(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    let can_send = {
        let sim = borrow_state(state)?;
        editor_mode_is(&sim, MODE_LAYOUT) && sim.housing.layout.room(&guid).is_some()
    };
    if !can_send {
        return Ok(0);
    }
    let request = LayoutRequest::RemoveRoom(guid.clone());
    submit(state, request, RoomChange::Remove(guid))
}

fn rotate_room(state: &mut LuaState) -> LuaResult<u32> {
    let room_guid = String::from_stack(state, 1)?;
    let left = bool::from_stack(state, 2)?;
    let can_send = {
        let sim = borrow_state(state)?;
        let room = sim.housing.layout.room(&room_guid);
        editor_mode_is(&sim, MODE_LAYOUT)
            && room.is_some_and(|room| room.connection_count >= CONNECTIONS_TO_ROTATE)
    };
    if !can_send {
        return Ok(0);
    }
    let request = LayoutRequest::RotateRoom {
        room_guid: Some(room_guid.clone()),
        left,
    };
    submit(state, request, RoomChange::Rotate { room_guid, left })
}

fn start_view_drag(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    if editor_mode_is(&sim, MODE_LAYOUT) {
        sim.housing.editing_input.view_dragged = true;
    }
    Ok(0)
}

/// VERIFIED: it needs no active layout.
fn stop_view_drag(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.housing.editing_input.view_dragged = false;
    Ok(0)
}

/// INFERRED: a removal gives `HOUSING_LAYOUT_ROOM_REMOVED`, a rotation gives
/// `HOUSING_LAYOUT_ROOM_MOVED`, and the service keeps the base room.
pub fn complete(state: &mut LuaState, change: RoomChange) -> LuaResult<()> {
    match change {
        RoomChange::Remove(guid) => complete_removal(state, &guid),
        RoomChange::Rotate { room_guid, left } => complete_rotation(state, &room_guid, left),
    }
}

fn complete_removal(state: &mut LuaState, guid: &str) -> LuaResult<()> {
    let had_selection = {
        let mut sim = borrow_state_mut(state)?;
        let housing = &mut sim.housing;
        if housing.layout.room(guid).is_none() || housing.is_base_room(guid) {
            return Ok(());
        }
        housing.take_out_room(guid);
        housing.layout.selection_is_in(guid)
    };
    if had_selection {
        clear_room_selection(state)?;
    }
    dispatch_event_now(state, "HOUSING_LAYOUT_ROOM_REMOVED", &[])
}

fn complete_rotation(state: &mut LuaState, guid: &str, left: bool) -> LuaResult<()> {
    {
        let mut sim = borrow_state_mut(state)?;
        let rooms = &mut sim.housing.layout.rooms;
        let Some(room) = rooms.iter_mut().find(|room| room.room_guid == guid) else {
            return Ok(());
        };
        let turn = if left { QUARTER_TURNS - 1 } else { 1 };
        room.quarter_turns = (room.quarter_turns + turn) % QUARTER_TURNS;
    }
    dispatch_event_now(state, "HOUSING_LAYOUT_ROOM_MOVED", &[])
}
