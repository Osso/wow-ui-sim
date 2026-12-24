//! Legacy Battle.net friend reads for the Mists, Era and Anniversary friends panel.
//! Return order follows the stock readers (`Classic/FriendsFrame.lua`, `UIParent.lua`).
//! INFERRED: a value that the friend model lacks is nil or false, an unknown index or ID
//! returns no values, and only online game accounts are listed. The 22 game-account values
//! follow clean-room answer 197 (Mists VERIFIED, Era and Anniversary INFERRED).

use crate::lua_api::globals::real::bnet_blocked_list::account_id;
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_api::state_types::{BnetFriend, BnetGameAccount};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// `BNET_CLIENT_WOW`: only this client program has WoW character data.
const WOW_CLIENT: &str = "WoW";

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let functions: [(&str, rilua::RustFn); 7] = [
        ("BNGetFriendInfo", friend_info),
        ("BNGetFriendInfoByID", friend_info_by_id),
        ("BNGetNumFriendGameAccounts", num_friend_game_accounts),
        ("BNGetFriendGameAccountInfo", friend_game_account_info),
        ("BNGetGameAccountInfo", game_account_info),
        ("BNGetGameAccountInfoByGUID", game_account_info_by_guid),
        ("BNGetFriendInviteInfo", friend_invite_info),
    ];
    for (name, function) in functions {
        table_set_rust_fn_static(state, state.global, name, function)?;
    }
    Ok(())
}

pub(super) fn online_accounts(friend: &BnetFriend) -> impl Iterator<Item = &BnetGameAccount> {
    friend
        .game_accounts
        .iter()
        .filter(|account| account.is_online)
}

/// INFERRED: the focused online account, else the first online one.
pub(super) fn primary_account(friend: &BnetFriend) -> Option<&BnetGameAccount> {
    online_accounts(friend)
        .find(|account| account.has_focus)
        .or_else(|| online_accounts(friend).next())
}

pub(super) fn friend_at(state: &LuaState, index: i32) -> LuaResult<Option<BnetFriend>> {
    let sim = borrow_state(state)?;
    let offset = usize::try_from(index)
        .ok()
        .and_then(|index| index.checked_sub(1));
    Ok(offset.and_then(|offset| sim.bnet_friends.get(offset).cloned()))
}

fn friend_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    match friend_at(state, index)? {
        Some(friend) => Ok(push_friend_info(state, &friend)),
        None => Ok(0),
    }
}

fn friend_info_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = account_id(state)?;
    let friend = borrow_state(state)?
        .bnet_friends
        .iter()
        .find(|friend| friend.bnet_account_id == id)
        .cloned();
    Ok(friend.map_or(0, |friend| push_friend_info(state, &friend)))
}

fn push_text(state: &mut LuaState, text: &str) {
    let value = create_string(state, text);
    state.push(value);
}

fn push_optional_text(state: &mut LuaState, text: Option<&str>) {
    let value = text.map_or(Val::Nil, |text| create_string(state, text));
    state.push(value);
}

fn push_number(state: &mut LuaState, number: i32) {
    state.push(Val::Num(f64::from(number)));
}

fn push_friend_info(state: &mut LuaState, friend: &BnetFriend) -> u32 {
    push_number(state, friend.bnet_account_id);
    push_text(state, &friend.account_name);
    push_text(state, &friend.battle_tag);
    state.push(Val::Bool(friend.is_battle_tag_friend));
    push_friend_presence(state, friend);
    push_friend_details(state, friend);
    18
}

/// Results 5 to 11.
fn push_friend_presence(state: &mut LuaState, friend: &BnetFriend) {
    let account = primary_account(friend);
    push_optional_text(
        state,
        account.map(|account| account.character_name.as_str()),
    );
    let id = account.map_or(Val::Nil, |a| Val::Num(f64::from(a.game_account_id)));
    state.push(id);
    push_optional_text(
        state,
        account.map(|account| account.client_program.as_str()),
    );
    state.push(Val::Bool(account.is_some()));
    push_number(state, friend.last_online_time);
    state.push(Val::Bool(friend.is_afk));
    state.push(Val::Bool(friend.is_dnd));
}

/// Results 12 to 18. No Scroll of Resurrection state exists, so `canSoR` is false.
fn push_friend_details(state: &mut LuaState, friend: &BnetFriend) {
    push_text(state, &friend.custom_message);
    push_text(state, &friend.note);
    state.push(Val::Bool(friend.is_friend));
    push_number(state, friend.custom_message_time);
    state.push(Val::Bool(false));
    state.push(Val::Bool(friend.raf_link_type != 0));
    let can_summon = primary_account(friend).is_some_and(|account| account.can_summon);
    state.push(Val::Bool(can_summon));
}

fn num_friend_game_accounts(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let count = friend_at(state, index)?.map_or(0, |friend| online_accounts(&friend).count());
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn friend_game_account_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let account_index = usize::try_from(i32::from_stack(state, 2)?).unwrap_or(0);
    let Some(friend) = friend_at(state, index)? else {
        return Ok(0);
    };
    let account = account_index
        .checked_sub(1)
        .and_then(|offset| online_accounts(&friend).nth(offset));
    Ok(account.map_or(0, |account| push_game_account(state, &friend, account)))
}

fn find_game_account(
    state: &mut LuaState,
    matches: impl Fn(&BnetGameAccount) -> bool,
) -> LuaResult<u32> {
    let found = borrow_state(state)?.bnet_friends.iter().find_map(|friend| {
        let account = friend.game_accounts.iter().find(|a| matches(a))?;
        Some((friend.clone(), account.clone()))
    });
    Ok(found.map_or(0, |(friend, account)| {
        push_game_account(state, &friend, &account)
    }))
}

fn game_account_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(id) = Option::<i32>::from_stack(state, 1)? else {
        return Ok(0);
    };
    find_game_account(state, |account| account.game_account_id == id)
}

fn game_account_info_by_guid(state: &mut LuaState) -> LuaResult<u32> {
    let Some(guid) = Option::<String>::from_stack(state, 1)? else {
        return Ok(0);
    };
    find_game_account(state, |account| account.wow_account_guid == guid)
}

fn push_game_account(state: &mut LuaState, friend: &BnetFriend, account: &BnetGameAccount) -> u32 {
    push_character(state, account);
    push_text(state, &friend.custom_message);
    push_number(state, friend.custom_message_time);
    state.push(Val::Bool(account.is_online));
    push_number(state, account.game_account_id);
    push_number(state, friend.bnet_account_id);
    state.push(Val::Bool(account.is_game_afk));
    state.push(Val::Bool(account.is_game_busy));
    push_wow_identity(state, account);
    22
}

/// Results 1 to 12. Outside WoW the character fields are empty strings and the realm ID is 0.
/// Result 9 is always empty; the level (11) is a string.
fn push_character(state: &mut LuaState, account: &BnetGameAccount) {
    let wow = account.client_program == WOW_CLIENT;
    let text = |state: &mut LuaState, value: &str| push_text(state, if wow { value } else { "" });
    state.push(Val::Bool(account.has_focus));
    text(state, &account.character_name);
    push_text(state, &account.client_program);
    text(state, &account.realm_name);
    push_number(state, if wow { account.realm_id } else { 0 });
    text(state, &account.faction_name);
    text(state, &account.race_name);
    text(state, &account.class_name);
    push_text(state, "");
    text(state, &account.area_name);
    text(state, &account.character_level.to_string());
    push_text(state, &account.rich_presence);
}

/// Results 20 to 22: player GUID (nil without one), WoW project ID and realm display name.
fn push_wow_identity(state: &mut LuaState, account: &BnetGameAccount) {
    let wow = account.client_program == WOW_CLIENT;
    let guid = Some(account.wow_account_guid.as_str()).filter(|guid| wow && !guid.is_empty());
    push_optional_text(state, guid);
    push_number(state, if wow { account.wow_project_id } else { 0 });
    let display_name = if wow {
        account.realm_display_name.as_str()
    } else {
        ""
    };
    push_text(state, display_name);
}

/// The stock readers use `inviteID, accountName, isBattleTag`.
fn friend_invite_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = usize::try_from(i32::from_stack(state, 1)?).unwrap_or(0);
    let invite = {
        let sim = borrow_state(state)?;
        index
            .checked_sub(1)
            .and_then(|offset| sim.bnet_friend_invites.get(offset).cloned())
    };
    let Some(invite) = invite else {
        return Ok(0);
    };
    push_number(state, invite.invite_id);
    push_text(state, &invite.account_name);
    state.push(Val::Bool(invite.friend_level == 1));
    Ok(3)
}
