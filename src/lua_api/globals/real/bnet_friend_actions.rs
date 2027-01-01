//! INFERRED legacy account-ID operations over the shared Battle.net friend model.

use super::bnet_blocked_list::account_id;
#[cfg(not(feature = "client-wrath"))]
use super::bnet_blocked_list::is_blocked;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::state_types::BnetFriend;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
use sim_combat::lua_api::globals::real::bnet_friend_actions::accept_invite;
use sim_combat::lua_api::globals::real::bnet_friend_actions::decline_invite;
#[cfg(not(feature = "client-wrath"))]
use sim_combat::lua_api::globals::real::bnet_friend_actions::display_name;
use sim_combat::lua_api::globals::real::bnet_friend_actions::is_friend;
use sim_combat::lua_api::globals::real::bnet_friend_actions::is_self;
#[cfg(not(feature = "client-wrath"))]
use sim_combat::lua_api::globals::real::bnet_friend_actions::set_favorite;
use sim_combat::lua_api::globals::real::bnet_friend_actions::set_note;
use sim_combat::lua_api::globals::real::bnet_friend_actions::take_friend;

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    let s = lua.state_mut();
    #[cfg(not(feature = "client-wrath"))]
    register_later_names(s)?;
    table_set_rust_fn_static(s, s.global, "BNIsFriend", is_friend)?;
    table_set_rust_fn_static(s, s.global, "BNIsSelf", is_self)?;
    table_set_rust_fn_static(s, s.global, "BNRemoveFriend", remove_friend)?;
    table_set_rust_fn_static(s, s.global, "BNSetFriendNote", set_note)?;
    table_set_rust_fn_static(s, s.global, "BNAcceptFriendInvite", accept_invite)?;
    table_set_rust_fn_static(s, s.global, "BNDeclineFriendInvite", decline_invite)?;
    #[cfg(feature = "retail-12-1-5")]
    table_set_rust_fn_static(
        s,
        s.global,
        "BNSetBlocked",
        crate::c_api::c_battle_net::blocked::set_blocked,
    )?;
    Ok(())
}

/// Names that 3.3.5 does not have.
#[cfg(not(feature = "client-wrath"))]
fn register_later_names(s: &mut LuaState) -> LuaResult<()> {
    table_set_rust_fn_static(s, s.global, "BNGetDisplayName", display_name)?;
    table_set_rust_fn_static(s, s.global, "BNIsBlocked", is_blocked)?;
    table_set_rust_fn_static(s, s.global, "BNSetFriendFavoriteFlag", set_favorite)
}

fn remove_friend(s: &mut LuaState) -> LuaResult<u32> {
    let id = account_id(s)?;
    let Some(removed) = take_friend(&mut *borrow_state_mut(s)?, id) else {
        return Ok(0);
    };
    dispatch_event_now(s, "BN_FRIEND_LIST_SIZE_CHANGED", &[Val::Num(f64::from(id))])?;
    leave_conversations(s, &removed)?;
    Ok(0)
}

#[cfg(feature = "client-wrath")]
fn leave_conversations(s: &mut LuaState, friend: &BnetFriend) -> LuaResult<()> {
    use super::battle_net_friends::wrath_conversations;
    wrath_conversations::remove_member(s, friend.bnet_account_id, &friend.account_name)
}

/// Only Wrath models conversations.
#[cfg(not(feature = "client-wrath"))]
fn leave_conversations(_: &mut LuaState, _: &BnetFriend) -> LuaResult<()> {
    Ok(())
}
