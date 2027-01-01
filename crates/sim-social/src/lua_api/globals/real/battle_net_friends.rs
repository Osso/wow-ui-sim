//! INFERRED legacy Battle.net friend counts from supplied friend and game-account state.

#[cfg(any(classic_client_api, feature = "client-wrath"))]
use sim_base::lua_api::globals::real::battle_net_friends::friend_at;
#[cfg(any(classic_client_api, feature = "client-wrath"))]
use sim_base::lua_api::globals::real::battle_net_friends::online_accounts;
#[cfg(any(classic_client_api, feature = "client-wrath"))]
use sim_base::lua_api::globals::real::battle_net_friends::primary_account;
#[cfg(any(modern_retail_api, classic_client_api))]
pub mod battle_tag_checks;
#[cfg(classic_client_api)]
pub mod classic;
pub mod friend_of_friend;
pub mod requests;
#[cfg(feature = "client-wrath")]
pub mod wrath;
#[cfg(feature = "client-wrath")]
pub mod wrath_account;
#[cfg(feature = "client-wrath")]
pub mod wrath_conversations;

use crate::c_api::c_friend_list::bnet_friend_display_index;
use crate::c_api::c_friend_list::{bnet_friend_at, bnet_friends_in_display_order};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::SimState;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;

/// The zero-based offset of a one-based index argument; none below 1.
#[cfg(feature = "client-wrath")]
fn one_based_offset(state: &LuaState, arg: i32) -> LuaResult<Option<usize>> {
    let index = i32::from_stack(state, arg)?;
    Ok(index
        .checked_sub(1)
        .and_then(|offset| usize::try_from(offset).ok()))
}

/// Counts and selection of the friend list, on every client.
pub fn register_friend_list(state: &mut LuaState) -> LuaResult<()> {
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
    table_set_rust_fn_static(state, state.global, "BNGetSelectedFriend", selected_friend)?;
    Ok(())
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
