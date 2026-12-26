//! INFERRED legacy account-ID operations over the shared Battle.net friend model.

use super::bnet_blocked_list::account_id;
#[cfg(not(feature = "client-wrath"))]
use super::bnet_blocked_list::is_blocked;
use crate::c_api::c_friend_list::bnet_friend_display_index;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
#[cfg(not(feature = "client-wrath"))]
use crate::lua_api::methods::create_string;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::SimState;
use crate::lua_api::state_types::{BnetFriend, BnetFriendInvite};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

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

fn friend_offset(sim: &SimState, id: i32) -> Option<usize> {
    sim.bnet_friends
        .iter()
        .position(|friend| friend.bnet_account_id == id && friend.is_friend)
}

#[cfg(not(feature = "client-wrath"))]
fn display_name(s: &mut LuaState) -> LuaResult<u32> {
    let id = account_id(s)?;
    let name = {
        let sim = borrow_state(s)?;
        sim.bnet_friends
            .iter()
            .find(|friend| friend.bnet_account_id == id)
            .map(|friend| friend.account_name.clone())
            .or_else(|| {
                sim.bnet_friend_invites
                    .iter()
                    .find(|invite| invite.invite_id == id)
                    .map(|invite| invite.account_name.clone())
            })
    };
    let value = name
        .as_deref()
        .map_or(Val::Nil, |name| create_string(s, name));
    s.push(value);
    Ok(1)
}

fn is_friend(s: &mut LuaState) -> LuaResult<u32> {
    let id = account_id(s)?;
    let found = friend_offset(&*borrow_state(s)?, id).is_some();
    s.push(Val::Bool(found));
    Ok(1)
}

fn is_self(s: &mut LuaState) -> LuaResult<u32> {
    let id = account_id(s)?;
    let found = is_local_account(&*borrow_state(s)?, id);
    s.push(Val::Bool(found));
    Ok(1)
}

#[cfg(not(any(feature = "client-wrath", classic_client_api)))]
fn is_local_account(sim: &SimState, id: i32) -> bool {
    sim.player_bnet_account_present && sim.player_bnet_info.account_id == id
}

#[cfg(any(feature = "client-wrath", classic_client_api))]
fn is_local_account(sim: &SimState, id: i32) -> bool {
    sim.legacy_bnet.local_account_id == Some(id)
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

fn take_friend(sim: &mut SimState, id: i32) -> Option<BnetFriend> {
    let removed = sim.bnet_friends.remove(friend_offset(sim, id)?);
    for (index, friend) in sim.bnet_friends.iter_mut().enumerate() {
        friend.friend_index = (index + 1) as i32;
    }
    if sim.bnet_selected_friend_id == Some(id) {
        sim.bnet_selected_friend_id = None;
    }
    Some(removed)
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

fn update_friend(
    s: &mut LuaState,
    id: i32,
    update: impl FnOnce(&mut BnetFriend) -> bool,
) -> LuaResult<u32> {
    let index = {
        let mut sim = borrow_state_mut(s)?;
        let Some(offset) = friend_offset(&sim, id) else {
            return Ok(0);
        };
        if !update(&mut sim.bnet_friends[offset]) {
            return Ok(0);
        }
        bnet_friend_display_index(&sim, id)
    };
    if let Some(index) = index {
        dispatch_event_now(s, "BN_FRIEND_INFO_CHANGED", &[Val::Num(f64::from(index))])?;
    }
    Ok(0)
}

fn set_note(s: &mut LuaState) -> LuaResult<u32> {
    let id = account_id(s)?;
    let note = String::from_stack(s, 2)?;
    update_friend(s, id, |friend| {
        if friend.note == note {
            return false;
        }
        friend.note = note;
        true
    })
}

#[cfg(not(feature = "client-wrath"))]
fn set_favorite(s: &mut LuaState) -> LuaResult<u32> {
    let id = account_id(s)?;
    let flag = bool::from_stack(s, 2)?;
    update_friend(s, id, |friend| {
        if friend.is_favorite == flag {
            return false;
        }
        friend.is_favorite = flag;
        true
    })
}

fn take_invite(sim: &mut SimState, id: i32) -> Option<BnetFriendInvite> {
    let index = sim
        .bnet_friend_invites
        .iter()
        .position(|invite| invite.invite_id == id)?;
    Some(sim.bnet_friend_invites.remove(index))
}

fn decline_invite(s: &mut LuaState) -> LuaResult<u32> {
    let id = account_id(s)?;
    let removed = take_invite(&mut *borrow_state_mut(s)?, id).is_some();
    if removed {
        dispatch_event_now(s, "BN_FRIEND_INVITE_REMOVED", &[])?;
    }
    Ok(0)
}

fn accept_invite(s: &mut LuaState) -> LuaResult<u32> {
    let id = account_id(s)?;
    let accepted = {
        let mut sim = borrow_state_mut(s)?;
        let Some(invite) = take_invite(&mut sim, id) else {
            return Ok(0);
        };
        add_accepted_friend(&mut sim, invite)
    };
    dispatch_event_now(s, "BN_FRIEND_INVITE_REMOVED", &[])?;
    if let Some(account_id) = accepted {
        dispatch_event_now(
            s,
            "BN_FRIEND_LIST_SIZE_CHANGED",
            &[Val::Num(f64::from(account_id))],
        )?;
    }
    Ok(0)
}

fn add_accepted_friend(sim: &mut SimState, invite: BnetFriendInvite) -> Option<i32> {
    if sim
        .bnet_friends
        .iter()
        .any(|friend| friend.battle_tag.eq_ignore_ascii_case(&invite.battle_tag))
    {
        return None;
    }
    // INFERRED: retain supplied invite identity when it is not already assigned.
    let id = if sim
        .bnet_friends
        .iter()
        .any(|friend| friend.bnet_account_id == invite.invite_id)
    {
        sim.bnet_friends
            .iter()
            .map(|friend| friend.bnet_account_id)
            .max()?
            .checked_add(1)?
    } else {
        invite.invite_id
    };
    let index = (sim.bnet_friends.len() + 1) as i32;
    sim.bnet_friends.push(accepted_friend(invite, id, index));
    Some(id)
}

fn accepted_friend(invite: BnetFriendInvite, id: i32, index: i32) -> BnetFriend {
    BnetFriend {
        friend_index: index,
        bnet_account_guid: format!("BNet-0-{id}"),
        bnet_account_id: id,
        battle_tag: invite.battle_tag,
        account_name: invite.account_name,
        friend_level: invite.friend_level,
        is_battle_tag_friend: invite.friend_level == 1,
        is_friend: true,
        note: String::new(),
        custom_title_friend_name: None,
        friend_tags: Vec::new(),
        custom_message: String::new(),
        custom_message_time: 0,
        appear_offline: false,
        is_favorite: false,
        is_afk: false,
        is_dnd: false,
        last_online_time: 0,
        raf_link_type: 0,
        game_accounts: Vec::new(),
    }
}
