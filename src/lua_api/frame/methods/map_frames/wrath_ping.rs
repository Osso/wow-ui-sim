//! Wrath local minimap ping publication, independent of group membership.

use super::stack_num;
use crate::lua_api::frame::methods::core_state::laid_out_size;
use crate::lua_api::globals::group_queries::unit_exists_in_state;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state_mut, create_string};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn publish_local_ping(state: &mut LuaState, id: u64) -> LuaResult<u32> {
    let position = read_ping_position(state, id)?;
    {
        let mut sim = borrow_state_mut(state)?;
        if !unit_exists_in_state(&sim, "player") {
            return Ok(0);
        }
        if let Some(frame) = sim.widgets.get_mut_visual(id) {
            frame.minimap_ping_position = Some(position);
        }
    }
    let player = create_string(state, "player");
    dispatch_event_now(
        state,
        "MINIMAP_PING",
        &[
            player,
            Val::Num(position.0 as f64),
            Val::Num(position.1 as f64),
        ],
    )?;
    Ok(0)
}

/// INFERRED: the event and `GetPingPosition` give the offset from the center in widths and heights
/// of the minimap, because `Minimap_SetPing` multiplies by `GetWidth` and `GetHeight`, and
/// `Minimap_OnClick` passes the offset of the click in units. The rotation of the map is not
/// modeled.
fn read_ping_position(state: &mut LuaState, id: u64) -> LuaResult<(f32, f32)> {
    let (Some(x), Some(y)) = (stack_num(state, 2), stack_num(state, 3)) else {
        return Ok((0.0, 0.0));
    };
    let (width, height) = laid_out_size(state, id)?;
    let share = |offset: f64, size: f32| {
        if size > 0.0 {
            offset as f32 / size
        } else {
            0.0
        }
    };
    Ok((share(x, width), share(y, height)))
}
