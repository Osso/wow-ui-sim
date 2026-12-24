//! Text that the local account sends: whispers and its broadcast. No network service is contacted.

use crate::lua_api::SimState;
use crate::lua_api::globals::channel_verbs::local_chat_payload;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, val_to_string};
use crate::lua_api::state::MessageLogEntry;
use crate::lua_bridge::stack_val;
#[cfg(feature = "bnet-chat")]
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::table_security::unwrap_secret;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub(crate) const BNET_BYTE_LIMIT: usize = 4078;

#[cfg(feature = "bnet-chat")]
pub(super) fn register(state: &mut LuaState, namespace: super::BattleNetTable) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "SendWhisper", send_whisper)?;
    table_set_rust_fn_static(state, namespace, "SetCustomMessage", set_custom_message)
}

/// `SendWhisper(bnetAccountID, text) -> success`. An accepted whisper comes back
/// as `CHAT_MSG_BN_WHISPER_INFORM`, the event that prints "To name: text".
pub(crate) fn send_whisper(state: &mut LuaState) -> LuaResult<u32> {
    let account = unwrap_secret(state, stack_val(state, 1))?;
    let Val::Num(account) = account else {
        return Err(runtime_error("bnetAccountID must be a number"));
    };
    let text = read_text(state, 2)?;
    let recipient = whisper_recipient(&*borrow_state(state)?, account, &text);
    let accepted = recipient.is_some();
    if let Some(name) = recipient {
        borrow_state_mut(state)?.message_log.push(MessageLogEntry {
            kind: "bnet_whisper".into(),
            prefix: String::new(),
            message: text.clone(),
            channel: String::new(),
            target: account.to_string(),
        });
        publish_whisper_inform(state, &text, &name, account)?;
    }
    state.push(Val::Bool(accepted));
    Ok(1)
}

/// The account name of the friend who gets the whisper.
/// INFERRED: local acceptance requires a known online account and <=4078 bytes.
/// Chat lockdown shares the simulator's existing messaging restriction input.
fn whisper_recipient(sim: &SimState, account: f64, text: &str) -> Option<String> {
    if chat_is_locked(sim) || text.len() > BNET_BYTE_LIMIT {
        return None;
    }
    let friend = sim.bnet_friends.iter().find(|friend| {
        f64::from(friend.bnet_account_id) == account
            && !friend.appear_offline
            && friend.game_accounts.iter().any(|game| game.is_online)
    })?;
    Some(friend.account_name.clone())
}

fn publish_whisper_inform(
    state: &mut LuaState,
    text: &str,
    name: &str,
    account: f64,
) -> LuaResult<()> {
    let mut payload = local_chat_payload(state);
    payload[0] = create_string(state, text);
    payload[1] = create_string(state, name);
    payload[12] = Val::Num(account);
    dispatch_event_now(state, "CHAT_MSG_BN_WHISPER_INFORM", &payload)
}

/// `SetCustomMessage(text) -> success`. `BN_CUSTOM_MESSAGE_CHANGED` has no account
/// for the player's own text (`Classic/FriendsFrame.lua:342-348`).
#[cfg(feature = "bnet-chat")]
fn set_custom_message(state: &mut LuaState) -> LuaResult<u32> {
    let text = read_text(state, 1)?;
    // INFERRED: bounded local broadcast, not a remote Battle.net acknowledgement.
    let accepted = text.len() <= BNET_BYTE_LIMIT && !chat_is_locked(&*borrow_state(state)?);
    if accepted {
        borrow_state_mut(state)?.bnet_custom_message = text;
        super::queue_account_event(state, "BN_CUSTOM_MESSAGE_CHANGED")?;
    }
    state.push(Val::Bool(accepted));
    Ok(1)
}

fn chat_is_locked(sim: &SimState) -> bool {
    #[cfg(feature = "retail-12-0-5")]
    {
        sim.chat_messaging_lockdown
    }
    #[cfg(not(feature = "retail-12-0-5"))]
    {
        let _ = sim;
        false
    }
}

fn read_text(state: &LuaState, index: i32) -> LuaResult<String> {
    let value = unwrap_secret(state, stack_val(state, index))?;
    let Val::Str(_) = value else {
        return Err(runtime_error(format!("argument {index} must be a string")));
    };
    val_to_string(state, value)
        .ok_or_else(|| runtime_error(format!("string at argument {index} is not valid UTF-8")))
}
