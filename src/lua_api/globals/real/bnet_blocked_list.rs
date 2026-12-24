//! Legacy Battle.net block-list queries for the FriendsFrame ignore window.
//! R88eh: one-based rows, identifier-backed selection, and native invalid-index errors.

use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::FromStack;
#[cfg(not(feature = "client-wrath"))]
use crate::{lua_api::methods::val_to_string, lua_bridge::stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    // Retail and Forever register these two in `bnet_friend_actions`.
    #[cfg(classic_client_api)]
    {
        use crate::c_api::c_battle_net::blocked::set_blocked;
        LuaApiMut::register_function(lua, "BNIsBlocked", is_blocked)?;
        LuaApiMut::register_function(lua, "BNSetBlocked", set_blocked)?;
    }
    LuaApiMut::register_function(lua, "BNGetNumBlocked", get_num_blocked)?;
    LuaApiMut::register_function(lua, "BNGetBlockedInfo", get_blocked_info)?;
    LuaApiMut::register_function(lua, "BNGetSelectedBlock", get_selected_block)?;
    LuaApiMut::register_function(lua, "BNSetSelectedBlock", set_selected_block)
}

fn get_num_blocked(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.bnet_blocked_entries.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn get_blocked_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let entry = {
        let sim = borrow_state(state)?;
        index
            .checked_sub(1)
            .and_then(|index| usize::try_from(index).ok())
            .and_then(|index| sim.bnet_blocked_entries.get(index).cloned())
    };
    match entry {
        Some(entry) => {
            let name = create_string(state, &entry.name);
            state.push(Val::Num(entry.blocked_id as f64));
            state.push(name);
        }
        None => return Err(rilua::runtime_error("BNGetBlockedInfo: invalid index")),
    }
    Ok(2)
}

fn get_selected_block(state: &mut LuaState) -> LuaResult<u32> {
    let selected_index = {
        let sim = borrow_state(state)?;
        sim.selected_bnet_block
            .and_then(|identity| {
                sim.bnet_blocked_entries
                    .iter()
                    .position(|entry| entry.blocked_id == identity)
            })
            .map_or(0, |index| index + 1)
    };
    state.push(Val::Num(selected_index as f64));
    Ok(1)
}

fn set_selected_block(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    sim.selected_bnet_block = index
        .checked_sub(1)
        .and_then(|index| usize::try_from(index).ok())
        .and_then(|index| sim.bnet_blocked_entries.get(index))
        .map(|entry| entry.blocked_id);
    Ok(0)
}

/// An account ID argument; hyperlinks pass it as a string.
#[cfg(not(feature = "client-wrath"))]
pub(super) fn account_id(state: &LuaState) -> LuaResult<i32> {
    let value = stack_val(state, 1);
    if matches!(value, Val::Str(_)) {
        return val_to_string(state, value)
            .and_then(|name| name.parse().ok())
            .ok_or_else(|| rilua::runtime_error("invalid Battle.net account ID"));
    }
    i32::from_stack(state, 1)
}

#[cfg(not(feature = "client-wrath"))]
pub(super) fn is_blocked(state: &mut LuaState) -> LuaResult<u32> {
    let id = account_id(state)?;
    let found = borrow_state(state)?
        .bnet_blocked_entries
        .iter()
        .any(|entry| entry.blocked_id == id);
    state.push(Val::Bool(found));
    Ok(1)
}
