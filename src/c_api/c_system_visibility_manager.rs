//! `C_SystemVisibilityManager`: a set bit hides a UI system (VERIFIED on Retail: clean-room answer
//! 516). In the client only spell effects set and clear the bits; here `A_Admin` does.

use super::helpers::{bad_argument, register_methods};
use super::number_argument::read_enum_number;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// `Enum.UISystemType.InGameNavigation`, the only value.
const IN_GAME_NAVIGATION: i32 = 0;

const VISIBLE_USAGE: &str =
    "Usage: local visible = C_SystemVisibilityManager.IsSystemVisible(system)";
const ADMIN_USAGE: &str = "Usage: A_Admin.SetSystemVisible(system, visible)";

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_SystemVisibilityManager",
        &[("IsSystemVisible", is_system_visible)],
    )
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetSystemVisible", set_system_visible)
}

/// The bit of the `UISystemType` argument. The error of another value is INFERRED.
fn read_system_bit(state: &LuaState, function: &str, usage: &str) -> LuaResult<u32> {
    match read_enum_number(state, 1, usage)? {
        IN_GAME_NAVIGATION => Ok(1 << IN_GAME_NAVIGATION),
        _ => Err(bad_argument(1, function, usage)),
    }
}

fn is_system_visible(state: &mut LuaState) -> LuaResult<u32> {
    let bit = read_system_bit(state, "IsSystemVisible", VISIBLE_USAGE)?;
    let visible = borrow_state(state)?.hidden_ui_systems & bit == 0;
    state.push(Val::Bool(visible));
    Ok(1)
}

/// The client sends the event for each write, also when the bit stays the same.
fn set_system_visible(state: &mut LuaState) -> LuaResult<u32> {
    let bit = read_system_bit(state, "SetSystemVisible", ADMIN_USAGE)?;
    let visible = bool::from_stack(state, 2)?;
    {
        let mut sim = borrow_state_mut(state)?;
        if visible {
            sim.hidden_ui_systems &= !bit;
        } else {
            sim.hidden_ui_systems |= bit;
        }
    }
    dispatch_event_now(state, "SYSTEM_VISIBILITY_CHANGED", &[])?;
    Ok(0)
}
