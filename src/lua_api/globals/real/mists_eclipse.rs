//! The direction of the balance energy of a druid (`EclipseBarFrame`).

use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, runtime_error};

/// The name of no direction (`ECLIPSE_MARKER_COORDS` in `Cata/EclipseBarFrame.lua:26`).
const NO_DIRECTION: &str = "none";

pub(crate) fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetEclipseDirection", get_direction)?;
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetEclipseDirection", set_direction)
}

fn get_direction(state: &mut LuaState) -> LuaResult<u32> {
    let direction = borrow_state(state)?.player.eclipse_direction;
    let direction = create_string(state, direction.unwrap_or(NO_DIRECTION));
    state.push(direction);
    Ok(1)
}

/// `A_Admin.SetEclipseDirection("sun" | "moon" | "none")`
fn set_direction(state: &mut LuaState) -> LuaResult<u32> {
    let direction = match String::from_stack(state, 1)?.as_str() {
        "sun" => Some("sun"),
        "moon" => Some("moon"),
        NO_DIRECTION => None,
        _ => {
            return Err(runtime_error(
                "A_Admin.SetEclipseDirection: expected sun, moon or none",
            ));
        }
    };
    let previous = std::mem::replace(
        &mut borrow_state_mut(state)?.player.eclipse_direction,
        direction,
    );
    if previous != direction {
        let direction = create_string(state, direction.unwrap_or(NO_DIRECTION));
        dispatch_event_now(state, "ECLIPSE_DIRECTION_CHANGE", &[direction])?;
    }
    Ok(0)
}
