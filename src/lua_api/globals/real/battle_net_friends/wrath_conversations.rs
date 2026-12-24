//! 3.3.5 Battle.net conversations. INFERRED from the stock Wrath readers. A
//! conversation holds the account IDs of its friends; the local player is implicit.
//! A new conversation is announced on the next timer pass, because the stock dialog
//! locks itself after `BNCreateConversation` returns (`BNConversations.lua:110-113`).

use super::{one_based_offset, primary_account};
use crate::lua_api::globals::channel_verbs::local_chat_payload;
use crate::lua_api::globals::real::bnet_blocked_list::account_id;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::{MessageLogEntry, SimState};
use crate::lua_api::state_types::PendingTimer;
use crate::lua_api::{next_timer_id, timer_layout};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::closure::{Closure, RustClosure};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

/// `BNGetMaxPlayersInConversation`, which includes the local player.
const MAX_PLAYERS: usize = 10;

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let functions: [(&str, rilua::RustFn); 8] = [
        ("BNCreateConversation", create),
        ("BNInviteToConversation", invite),
        ("BNLeaveConversation", leave),
        ("BNListConversation", list),
        ("BNSendConversationMessage", send_message),
        ("BNGetConversationInfo", info),
        ("BNGetNumConversationMembers", num_members),
        ("BNGetConversationMemberInfo", member_info),
    ];
    for (name, function) in functions {
        table_set_rust_fn_static(state, state.global, name, function)?;
    }
    Ok(())
}

/// Only an online friend can take part.
fn can_join(sim: &SimState, account: i32) -> bool {
    sim.bnet_friends.iter().any(|friend| {
        friend.bnet_account_id == account && friend.is_friend && primary_account(friend).is_some()
    })
}

fn members(state: &LuaState, id: i32) -> LuaResult<Option<Vec<i32>>> {
    Ok(borrow_state(state)?
        .legacy_bnet
        .conversations
        .get(&id)
        .cloned())
}

fn account_name(state: &LuaState, account: i32) -> LuaResult<Option<String>> {
    Ok(borrow_state(state)?
        .bnet_friends
        .iter()
        .find(|friend| friend.bnet_account_id == account)
        .map(|friend| friend.account_name.clone()))
}

/// The next free conversation number.
fn free_id(sim: &SimState) -> i32 {
    let used = &sim.legacy_bnet.conversations;
    (1..).find(|id| !used.contains_key(id)).unwrap_or(1)
}

fn create(state: &mut LuaState) -> LuaResult<u32> {
    let first = account_id(state)?;
    let second = i32::from_stack(state, 2)?;
    let created = {
        let mut sim = borrow_state_mut(state)?;
        let accepted = first != second && can_join(&sim, first) && can_join(&sim, second);
        accepted.then(|| {
            let id = free_id(&sim);
            sim.legacy_bnet
                .conversations
                .insert(id, vec![first, second]);
            sim.legacy_bnet.unannounced_conversations.push(id);
            id
        })
    };
    if created.is_some() {
        schedule_announcement(state)?;
    }
    state.push(Val::Bool(created.is_some()));
    Ok(1)
}

fn schedule_announcement(state: &mut LuaState) -> LuaResult<()> {
    let callback = Val::Function(state.gc.alloc_closure(Closure::Rust(RustClosure::new(
        announce_created,
        "BattleNet.ConversationCreated",
    ))));
    let id = next_timer_id(state)?;
    timer_layout::store_timer_callback(state, id, callback);
    let mut sim = borrow_state_mut(state)?;
    let owner_addon = sim.loading_addon_index.or(sim.executing_addon_index);
    let fire_at = sim.clock_now();
    sim.rilua_timers.push_back(PendingTimer {
        id,
        fire_at,
        interval: None,
        remaining: None,
        cancelled: false,
        owner_addon,
        callback_receives_timer: false,
        callback_arg: None,
    });
    Ok(())
}

fn announce_created(state: &mut LuaState) -> LuaResult<u32> {
    let created = std::mem::take(
        &mut borrow_state_mut(state)?
            .legacy_bnet
            .unannounced_conversations,
    );
    for id in created {
        let number = Val::Num(f64::from(id));
        dispatch_event_now(state, "BN_CHAT_CHANNEL_CREATE_SUCCEEDED", &[number])?;
        announce_joined(state, id)?;
    }
    Ok(0)
}

fn announce_joined(state: &mut LuaState, id: i32) -> LuaResult<()> {
    dispatch_event_now(state, "BN_CHAT_CHANNEL_JOINED", &[Val::Num(f64::from(id))])?;
    notice(state, id, "YOU_JOINED_CONVERSATION", None)
}

/// `CHAT_MSG_BN_CONVERSATION_NOTICE` or `_LIST`: arg1 key or text, arg2 name,
/// arg8 conversation number, arg13 presence ID.
fn publish(
    state: &mut LuaState,
    event: &str,
    text: &str,
    id: i32,
    member: Option<(i32, &str)>,
) -> LuaResult<()> {
    let mut payload = local_chat_payload(state);
    payload[0] = create_string(state, text);
    payload[1] = create_string(state, member.map_or("", |(_, name)| name));
    payload[7] = Val::Num(f64::from(id));
    payload[12] = Val::Num(f64::from(member.map_or(0, |(account, _)| account)));
    dispatch_event_now(state, event, &payload)
}

fn notice(state: &mut LuaState, id: i32, key: &str, member: Option<(i32, &str)>) -> LuaResult<()> {
    publish(state, "CHAT_MSG_BN_CONVERSATION_NOTICE", key, id, member)
}

fn invite(state: &mut LuaState) -> LuaResult<u32> {
    let id = account_id(state)?;
    let account = i32::from_stack(state, 2)?;
    let added = {
        let mut sim = borrow_state_mut(state)?;
        let joinable = can_join(&sim, account);
        sim.legacy_bnet
            .conversations
            .get_mut(&id)
            .filter(|list| joinable && !list.contains(&account) && list.len() < MAX_PLAYERS - 1)
            .map(|list| list.push(account))
            .is_some()
    };
    if added && let Some(name) = account_name(state, account)? {
        notice(state, id, "MEMBER_JOINED", Some((account, &name)))?;
    }
    Ok(0)
}

fn leave(state: &mut LuaState) -> LuaResult<u32> {
    let id = account_id(state)?;
    if members(state, id)?.is_none() {
        return Ok(0);
    }
    notice(state, id, "YOU_LEFT_CONVERSATION", None)?;
    borrow_state_mut(state)?
        .legacy_bnet
        .conversations
        .remove(&id);
    dispatch_event_now(state, "BN_CHAT_CHANNEL_LEFT", &[Val::Num(f64::from(id))])?;
    Ok(0)
}

/// A removed friend leaves every conversation. A conversation without another
/// member ends. INFERRED.
pub(crate) fn remove_member(state: &mut LuaState, account: i32, name: &str) -> LuaResult<()> {
    let left = take_member(&mut *borrow_state_mut(state)?, account);
    for (id, ended) in left {
        notice(state, id, "MEMBER_LEFT", Some((account, name)))?;
        if ended {
            dispatch_event_now(state, "BN_CHAT_CHANNEL_LEFT", &[Val::Num(f64::from(id))])?;
        }
    }
    Ok(())
}

/// The conversations that `account` left, each with whether it ended.
fn take_member(sim: &mut SimState, account: i32) -> Vec<(i32, bool)> {
    let mut left = Vec::new();
    sim.legacy_bnet.conversations.retain(|id, members| {
        let before = members.len();
        members.retain(|member| *member != account);
        if members.len() == before {
            return true;
        }
        left.push((*id, members.is_empty()));
        !members.is_empty()
    });
    left
}

fn list(state: &mut LuaState) -> LuaResult<u32> {
    let id = account_id(state)?;
    let Some(list) = members(state, id)? else {
        return Ok(0);
    };
    let mut names = Vec::with_capacity(list.len());
    for account in list {
        names.extend(account_name(state, account)?);
    }
    publish(
        state,
        "CHAT_MSG_BN_CONVERSATION_LIST",
        &names.join(", "),
        id,
        None,
    )?;
    Ok(0)
}

/// UNKNOWN: the echo of an own message carries the local account name, which the
/// Wrath model lacks, so the message is recorded and no chat event is published.
fn send_message(state: &mut LuaState) -> LuaResult<u32> {
    let id = account_id(state)?;
    let Val::Str(_) = stack_val(state, 2) else {
        return Err(runtime_error(
            "BNSendConversationMessage: text must be a string",
        ));
    };
    let message = String::from_stack(state, 2)?;
    if members(state, id)?.is_some() {
        borrow_state_mut(state)?.message_log.push(MessageLogEntry {
            kind: "bnet_conversation".into(),
            prefix: String::new(),
            message,
            channel: id.to_string(),
            target: String::new(),
        });
    }
    Ok(0)
}

/// The stock only truth-tests the result; the native value is UNKNOWN.
fn info(state: &mut LuaState) -> LuaResult<u32> {
    let id = account_id(state)?;
    if members(state, id)?.is_none() {
        return Ok(0);
    }
    state.push(Val::Bool(true));
    Ok(1)
}

fn num_members(state: &mut LuaState) -> LuaResult<u32> {
    let id = account_id(state)?;
    let count = members(state, id)?.map_or(0, |list| list.len());
    state.push(Val::Num(count as f64));
    Ok(1)
}

/// accountID, toonID, name.
fn member_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = account_id(state)?;
    let offset = one_based_offset(state, 2)?;
    let account = members(state, id)?.and_then(|list| list.get(offset?).copied());
    let Some(account) = account else { return Ok(0) };
    let (name, toon) = {
        let sim = borrow_state(state)?;
        let friend = sim
            .bnet_friends
            .iter()
            .find(|friend| friend.bnet_account_id == account);
        let Some(friend) = friend else { return Ok(0) };
        let toon = primary_account(friend).map(|toon| toon.game_account_id);
        (friend.account_name.clone(), toon)
    };
    state.push(Val::Num(f64::from(account)));
    state.push(toon.map_or(Val::Nil, |toon| Val::Num(f64::from(toon))));
    let name = create_string(state, &name);
    state.push(name);
    Ok(3)
}

/// `A_Admin.SetBattleNetConversation(id, accountID...)`: another player's
/// conversation that holds the local player. No account ID removes it.
pub(crate) fn set_conversation(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let count = (state.top - state.base) as i32;
    let accounts = (2..=count)
        .map(|index| i32::from_stack(state, index))
        .collect::<LuaResult<Vec<_>>>()?;
    let joined = store_conversation(&mut *borrow_state_mut(state)?, id, accounts)?;
    match joined {
        Some(true) => announce_joined(state, id)?,
        Some(false) => {
            dispatch_event_now(state, "BN_CHAT_CHANNEL_LEFT", &[Val::Num(f64::from(id))])?;
        }
        None => {}
    }
    Ok(0)
}

/// Some(true) for a new conversation, Some(false) for a removed one.
fn store_conversation(sim: &mut SimState, id: i32, accounts: Vec<i32>) -> LuaResult<Option<bool>> {
    let conversations = &sim.legacy_bnet.conversations;
    let existed = conversations.contains_key(&id);
    let known = |account: &i32| {
        sim.bnet_friends
            .iter()
            .any(|f| f.bnet_account_id == *account)
    };
    if id < 1 || accounts.len() >= MAX_PLAYERS || !accounts.iter().all(known) {
        return Err(runtime_error(
            "A_Admin.SetBattleNetConversation: expected a positive ID and existing accounts",
        ));
    }
    if accounts.is_empty() {
        sim.legacy_bnet.conversations.remove(&id);
        return Ok(existed.then_some(false));
    }
    sim.legacy_bnet.conversations.insert(id, accounts);
    Ok((!existed).then_some(true))
}
