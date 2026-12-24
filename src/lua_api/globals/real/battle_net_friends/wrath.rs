//! 3.3.5 Battle.net friend and toon reads over the shared friend model.
//! INFERRED from the stock Wrath readers and public API lists; no Wrath image was
//! available. An unknown index or ID returns no values, and only online game accounts
//! are toons. See `docs/specs/wrath-battle-net-friends.md`.

use super::{friend_at, online_accounts, primary_account};
use crate::c_api::c_friend_list::bnet_friends_in_display_order;
use crate::lua_api::globals::real::bnet_blocked_list::account_id;
use crate::lua_api::methods::{borrow_state, create_string, table_set_num};
use crate::lua_api::state_types::{BnetFriend, BnetGameAccount};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

/// `BNET_CLIENT_WOW`: only this client program has WoW character data.
const WOW_CLIENT: &str = "WoW";

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let functions: [(&str, rilua::RustFn); 8] = [
        ("BNGetFriendInfo", friend_info),
        ("BNGetFriendInfoByID", friend_info_by_id),
        ("BNGetFriendInviteInfo", friend_invite_info),
        ("BNGetToonInfo", toon_info),
        ("BNGetNumFriendToons", num_friend_toons),
        ("BNGetFriendToonInfo", friend_toon_info),
        ("BNGetCustomMessageTable", custom_message_table),
        ("BNSendWhisper", send_whisper),
    ];
    for (name, function) in functions {
        table_set_rust_fn_static(state, state.global, name, function)?;
    }
    Ok(())
}

/// The model holds one account name; the stock formats it as `"%s %s"` and tests
/// both parts, so the second part is empty for a one-word name.
pub(super) fn split_name(account_name: &str) -> (&str, &str) {
    account_name.split_once(' ').unwrap_or((account_name, ""))
}

fn push_text(state: &mut LuaState, text: &str) {
    let value = create_string(state, text);
    state.push(value);
}

fn push_optional_text(state: &mut LuaState, text: Option<&str>) {
    let value = text.map_or(Val::Nil, |text| create_string(state, text));
    state.push(value);
}

fn push_number(state: &mut LuaState, number: f64) {
    state.push(Val::Num(number));
}

fn friend_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let friend = friend_at(state, index)?;
    Ok(friend.map_or(0, |friend| push_friend_info(state, &friend)))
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

/// presenceID, givenName, surname, toonName, toonID, client, isOnline, lastOnline,
/// isAFK, isDND, messageText, noteText, isFriend, broadcastTime.
fn push_friend_info(state: &mut LuaState, friend: &BnetFriend) -> u32 {
    let (given_name, surname) = split_name(&friend.account_name);
    let toon = primary_account(friend);
    push_number(state, f64::from(friend.bnet_account_id));
    push_text(state, given_name);
    push_text(state, surname);
    push_optional_text(state, toon.map(|toon| toon.character_name.as_str()));
    state.push(toon.map_or(Val::Nil, |toon| Val::Num(f64::from(toon.game_account_id))));
    push_optional_text(state, toon.map(|toon| toon.client_program.as_str()));
    state.push(Val::Bool(toon.is_some()));
    push_number(state, friend.last_online_time as f64);
    state.push(Val::Bool(friend.is_afk));
    state.push(Val::Bool(friend.is_dnd));
    push_text(state, &friend.custom_message);
    push_text(state, &friend.note);
    state.push(Val::Bool(friend.is_friend));
    push_number(state, friend.custom_message_time as f64);
    14
}

/// inviteID, givenName, surname, message, timeSent, days. The invite model has no
/// message or age in days.
fn friend_invite_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let offset = index
        .checked_sub(1)
        .and_then(|index| usize::try_from(index).ok());
    let invite = {
        let sim = borrow_state(state)?;
        offset.and_then(|offset| sim.bnet_friend_invites.get(offset).cloned())
    };
    let Some(invite) = invite else { return Ok(0) };
    let (given_name, surname) = split_name(&invite.account_name);
    push_number(state, f64::from(invite.invite_id));
    push_text(state, given_name);
    push_text(state, surname);
    state.push(Val::Nil);
    push_number(state, invite.creation_timestamp as f64);
    state.push(Val::Nil);
    Ok(6)
}

fn online_toon(state: &LuaState, id: i32) -> LuaResult<Option<BnetGameAccount>> {
    let sim = borrow_state(state)?;
    Ok(sim
        .bnet_friends
        .iter()
        .flat_map(online_accounts)
        .find(|toon| toon.game_account_id == id)
        .cloned())
}

fn toon_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = account_id(state)?;
    let toon = online_toon(state, id)?;
    Ok(toon.map_or(0, |toon| push_toon_info(state, &toon)))
}

fn num_friend_toons(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let friend = friend_at(state, index)?;
    let count = friend.map_or(0, |friend| online_accounts(&friend).count());
    push_number(state, count as f64);
    Ok(1)
}

fn friend_toon_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let Some(offset) = usize::from_stack(state, 2)?.checked_sub(1) else {
        return Ok(0);
    };
    let friend = friend_at(state, index)?;
    let toon = friend.and_then(|friend| online_accounts(&friend).nth(offset).cloned());
    Ok(toon.map_or(0, |toon| push_toon_info(state, &toon)))
}

/// `PLAYER_FACTION_GROUP` keys: 0 is Horde and 1 is Alliance.
fn faction_number(faction_name: &str) -> Val {
    match faction_name {
        "Horde" => Val::Num(0.0),
        "Alliance" => Val::Num(1.0),
        _ => Val::Nil,
    }
}

/// hasFocus, toonName, client, realmName, faction, race, class, guild, zoneName,
/// level, gameText. The model has no guild.
fn push_toon_info(state: &mut LuaState, toon: &BnetGameAccount) -> u32 {
    let level = if toon.client_program == WOW_CLIENT {
        toon.character_level.to_string()
    } else {
        String::new()
    };
    state.push(Val::Bool(toon.has_focus));
    push_text(state, &toon.character_name);
    push_text(state, &toon.client_program);
    push_text(state, &toon.realm_name);
    state.push(faction_number(&toon.faction_name));
    push_text(state, &toon.race_name);
    push_text(state, &toon.class_name);
    state.push(Val::Nil);
    push_text(state, &toon.area_name);
    push_text(state, &level);
    push_text(state, &toon.rich_presence);
    11
}

/// Returns (broadcasts by friend index, online count, offline count).
fn custom_message_table(state: &mut LuaState) -> LuaResult<u32> {
    let broadcasts: Vec<(usize, String, bool)> =
        bnet_friends_in_display_order(&*borrow_state(state)?)
            .into_iter()
            .enumerate()
            .filter(|(_, friend)| !friend.custom_message.is_empty())
            .map(|(offset, friend)| {
                let online = primary_account(friend).is_some();
                (offset + 1, friend.custom_message.clone(), online)
            })
            .collect();
    let table = state.gc.alloc_table(Table::new());
    for (index, message, _) in &broadcasts {
        let message = create_string(state, message);
        table_set_num(state, table, *index as f64, message);
    }
    let online = broadcasts.iter().filter(|(_, _, online)| *online).count();
    state.push(Val::Table(table));
    push_number(state, online as f64);
    push_number(state, (broadcasts.len() - online) as f64);
    Ok(3)
}

/// The 3.3.5 global returns nothing; the shared sender's result is discarded.
fn send_whisper(state: &mut LuaState) -> LuaResult<u32> {
    crate::c_api::c_battle_net::outgoing::send_whisper(state)?;
    Ok(0)
}
