//! INFERRED legacy Battle.net friend counts from supplied friend and game-account state.

#[cfg(classic_client_api)]
mod classic;
#[cfg(classic_client_api)]
mod classic_requests;
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wrath",
    classic_client_api
))]
mod friend_of_friend;
#[cfg(any(feature = "client-wrath", classic_client_api))]
mod requests;
#[cfg(feature = "client-wrath")]
mod wrath;
#[cfg(feature = "client-wrath")]
mod wrath_account;
#[cfg(feature = "client-wrath")]
pub(crate) mod wrath_conversations;

#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wrath",
    classic_client_api
))]
use crate::c_api::c_friend_list::bnet_friend_display_index;
use crate::c_api::c_friend_list::{bnet_friend_at, bnet_friends_in_display_order};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::SimState;
#[cfg(any(feature = "client-wrath", classic_client_api))]
use crate::lua_api::state_types::{BnetFriend, BnetGameAccount};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

/// The zero-based offset of a one-based index argument; none below 1.
#[cfg(feature = "client-wrath")]
fn one_based_offset(state: &LuaState, arg: i32) -> LuaResult<Option<usize>> {
    let index = i32::from_stack(state, arg)?;
    Ok(index
        .checked_sub(1)
        .and_then(|offset| usize::try_from(offset).ok()))
}

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    #[cfg(classic_client_api)]
    register_classic(lua)?;
    #[cfg(feature = "client-wrath")]
    register_wrath(lua)?;
    let state = lua.state_mut();
    #[cfg(any(
        feature = "retail-12-1-5",
        feature = "client-wrath",
        classic_client_api
    ))]
    register_friend_requests(state)?;
    register_friend_list(state)
}

/// The friends-of-friends reads and the invite that Retail sends by name.
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wrath",
    classic_client_api
))]
fn register_friend_requests(state: &mut LuaState) -> LuaResult<()> {
    friend_of_friend::register(state)?;
    #[cfg(feature = "retail-12-1-5")]
    table_set_rust_fn_static(
        state,
        state.global,
        "BNSendFriendInvite",
        crate::c_api::c_battle_net::send_friend_request,
    )?;
    Ok(())
}

/// Counts and selection of the friend list, on every client.
fn register_friend_list(state: &mut LuaState) -> LuaResult<()> {
    table_set_rust_fn_static(state, state.global, "BNGetNumFriends", get_num_friends)?;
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
    #[cfg(any(
        feature = "retail-12-1-5",
        feature = "client-wrath",
        classic_client_api
    ))]
    table_set_rust_fn_static(state, state.global, "BNGetSelectedFriend", selected_friend)?;
    Ok(())
}

#[cfg(classic_client_api)]
fn register_classic(lua: &mut rilua::Lua) -> LuaResult<()> {
    super::bnet_friend_actions::register(lua)?;
    super::bnet_friend_index::register_all(lua)?;
    classic::register(lua.state_mut())?;
    requests::register(lua.state_mut())?;
    classic_requests::register(lua.state_mut())
}

#[cfg(feature = "client-wrath")]
fn register_wrath(lua: &mut rilua::Lua) -> LuaResult<()> {
    super::bnet_friend_actions::register(lua)?;
    wrath::register(lua.state_mut())?;
    wrath_account::register(lua.state_mut())?;
    requests::register(lua.state_mut())?;
    wrath_conversations::register(lua.state_mut())
}

#[cfg(any(feature = "client-wrath", classic_client_api))]
fn online_accounts(friend: &BnetFriend) -> impl Iterator<Item = &BnetGameAccount> {
    friend
        .game_accounts
        .iter()
        .filter(|account| account.is_online)
}

/// INFERRED: the focused online account, else the first online one.
#[cfg(any(feature = "client-wrath", classic_client_api))]
fn primary_account(friend: &BnetFriend) -> Option<&BnetGameAccount> {
    online_accounts(friend)
        .find(|account| account.has_focus)
        .or_else(|| online_accounts(friend).next())
}

/// The friend at a one-based list index.
#[cfg(any(feature = "client-wrath", classic_client_api))]
fn friend_at(state: &LuaState, index: i32) -> LuaResult<Option<BnetFriend>> {
    Ok(bnet_friend_at(&*borrow_state(state)?, index).cloned())
}

fn listed_invite_count(sim: &SimState) -> usize {
    #[cfg(feature = "client-wrath")]
    if !crate::c_api::c_friend_list::wrath_bnet_is_connected(sim) {
        return 0;
    }
    sim.bnet_friend_invites.len()
}

fn get_num_friends(state: &mut LuaState) -> LuaResult<u32> {
    let counts = {
        let sim = borrow_state(state)?;
        let listed = bnet_friends_in_display_order(&sim);
        let friends = listed.into_iter().filter(|friend| friend.is_friend);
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
    let count = listed_invite_count(&*borrow_state(state)?);
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn set_selected_friend(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    let selected = bnet_friend_at(&sim, index).map(|friend| friend.bnet_account_id);
    sim.bnet_selected_friend_id = selected;
    Ok(0)
}

#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wrath",
    classic_client_api
))]
fn selected_friend(state: &mut LuaState) -> LuaResult<u32> {
    let index = {
        let sim = borrow_state(state)?;
        let selected = sim.bnet_selected_friend_id;
        selected.and_then(|id| bnet_friend_display_index(&sim, id))
    };
    let index = index.unwrap_or(0);
    state.push(Val::Num(f64::from(index)));
    Ok(1)
}
