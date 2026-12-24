//! INFERRED legacy Battle.net friend counts from supplied friend and game-account state.

#[cfg(classic_client_api)]
mod classic;
#[cfg(classic_client_api)]
mod classic_requests;
#[cfg(any(feature = "retail-12-1-5", classic_client_api))]
mod friend_of_friend;

use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    #[cfg(classic_client_api)]
    register_classic(lua)?;
    let state = lua.state_mut();
    #[cfg(any(feature = "retail-12-1-5", classic_client_api))]
    friend_of_friend::register(state)?;
    table_set_rust_fn_static(state, state.global, "BNGetNumFriends", get_num_friends)?;
    #[cfg(feature = "retail-12-1-5")]
    table_set_rust_fn_static(
        state,
        state.global,
        "BNSendFriendInvite",
        crate::c_api::c_battle_net::send_friend_request,
    )?;
    table_set_rust_fn_static(
        state,
        state.global,
        "BNGetNumFriendInvites",
        get_num_friend_invites,
    )?;
    table_set_rust_fn_static(
        state,
        state.global,
        "BNSetSelectedFriend",
        set_selected_friend,
    )?;
    #[cfg(any(feature = "retail-12-1-5", classic_client_api))]
    table_set_rust_fn_static(state, state.global, "BNGetSelectedFriend", selected_friend)?;
    Ok(())
}

#[cfg(classic_client_api)]
fn register_classic(lua: &mut rilua::Lua) -> LuaResult<()> {
    super::bnet_friend_actions::register(lua)?;
    super::bnet_friend_index::register_all(lua)?;
    classic::register(lua.state_mut())?;
    classic_requests::register(lua.state_mut())
}

fn get_num_friends(state: &mut LuaState) -> LuaResult<u32> {
    let counts = {
        let sim = borrow_state(state)?;
        let friends = sim.bnet_friends.iter().filter(|friend| friend.is_friend);
        let mut counts = [0, 0, 0, 0];
        for friend in friends {
            let online = friend.game_accounts.iter().any(|account| account.is_online);
            counts[0] += 1;
            counts[1] += i32::from(online);
            counts[2] += i32::from(friend.is_favorite);
            counts[3] += i32::from(online && friend.is_favorite);
        }
        counts
    };
    for count in counts {
        state.push(Val::Num(count as f64));
    }
    Ok(4)
}

fn get_num_friend_invites(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.bnet_friend_invites.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn set_selected_friend(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    borrow_state_mut(state)?.bnet_selected_friend_index = Some(index);
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", classic_client_api))]
fn selected_friend(state: &mut LuaState) -> LuaResult<u32> {
    let index = borrow_state(state)?.bnet_selected_friend_index.unwrap_or(0);
    state.push(Val::Num(f64::from(index)));
    Ok(1)
}
