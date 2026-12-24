//! INFERRED local Battle.net friend-of-friend replies; no network requests.

use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let supported = cfg!(classic_client_api) || crate::client_profile::is_active_retail_12_1_5();
    if !supported {
        return Ok(());
    }
    table_set_rust_fn_static(state, state.global, "BNRequestFOFInfo", request)?;
    table_set_rust_fn_static(state, state.global, "BNGetNumFOF", counts)?;
    table_set_rust_fn_static(state, state.global, "BNGetFOFInfo", account_info)
}

fn request(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let available = {
        let mut sim = borrow_state_mut(state)?;
        let available = sim.world.friend_of_friend_rows.contains_key(&id);
        sim.world.active_friend_of_friend_account = available.then_some(id);
        available
    };
    if available {
        dispatch_event_now(state, "BN_REQUEST_FOF_SUCCEEDED", &[])?;
    }
    Ok(0)
}

fn counts(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let (mutual, potential) = {
        let sim = borrow_state(state)?;
        let rows = sim.world.friend_of_friend_rows.get(&id);
        rows.map_or((0, 0), |rows| {
            let mutual = rows.iter().filter(|row| row.mutual).count();
            (mutual, rows.len() - mutual)
        })
    };
    state.push(Val::Num(mutual as f64));
    state.push(Val::Num(potential as f64));
    Ok(2)
}

fn account_info(state: &mut LuaState) -> LuaResult<u32> {
    let show_mutual = Option::<bool>::from_stack(state, 1)?.unwrap_or(false);
    let show_potential = Option::<bool>::from_stack(state, 2)?.unwrap_or(false);
    let Some(index) = u32::from_stack(state, 3)?.checked_sub(1) else {
        return Ok(0);
    };
    let row = {
        let sim = borrow_state(state)?;
        select_row(&sim.world, show_mutual, show_potential, index as usize).cloned()
    };
    let Some(row) = row else { return Ok(0) };
    let name = create_string(state, &row.account_name);
    state.push(Val::Num(f64::from(row.id)));
    state.push(name);
    state.push(Val::Bool(row.mutual));
    Ok(3)
}

fn select_row(
    world: &crate::lua_api::state_types::WorldState,
    show_mutual: bool,
    show_potential: bool,
    index: usize,
) -> Option<&crate::lua_api::state_types::FriendOfFriend> {
    let id = world.active_friend_of_friend_account?;
    let rows = world.friend_of_friend_rows.get(&id)?;
    rows.iter()
        .filter(|row| {
            if row.mutual {
                show_mutual
            } else {
                show_potential
            }
        })
        .nth(index)
}
