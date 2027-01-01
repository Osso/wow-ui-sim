//! Supplied voice-service login state for the loaded Blizzard voice-toggle consumer.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::table_security::unwrap_secret;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if ACTIVE == ClientProfile::Wrath {
        return Ok(());
    }
    let namespace = super::ensure_namespace(state, "C_VoiceChat")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "CanPlayerUseVoiceChat",
        query_can_use_voice_chat,
    )?;
    // The Classic headset button reads it for each community stream (VoiceChatHeadsetButton.lua:191).
    table_set_rust_fn_static(
        state,
        namespace,
        "IsChannelJoinPending",
        is_channel_join_pending,
    )?;
    table_set_rust_fn_static(state, namespace, "IsLoggedIn", query_logged_in)?;
    #[cfg(not(feature = "client-wrath"))]
    table_set_rust_fn_static(
        state,
        namespace,
        "IsPlayerUsingVoice",
        is_player_using_voice,
    )?;
    if ACTIVE.shares_retail_12_api() {
        table_set_rust_fn_static(
            state,
            namespace,
            "GetJoinClubVoiceChannelError",
            get_join_club_voice_channel_error,
        )?;
        table_set_rust_fn_static(state, namespace, "Logout", logout)?;
        // INFERRED: without the voice service there is no proxy process, so no value.
        table_set_rust_fn_static(state, namespace, "GetProcesses", |_| Ok(0))?;
    }
    super::c_voice_chat_remote_voices::register(state, namespace)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    if ACTIVE == ClientProfile::Wrath {
        return Ok(builder);
    }
    builder
        .set_function("SetPlayerUsingVoice", set_player_using_voice)?
        .set_function("SetVoiceChatLoggedIn", set_logged_in)?
        .set_function("SetVoiceChatEnabled", set_enabled)?
        .set_function("SetVoiceChatConnected", set_connected)?
        .set_function("SetVoiceSettingsAccess", set_settings_access)?
        .set_function("SetCanPlayerUseVoiceChat", set_can_use_voice_chat)?
        .set_function(
            "SetJoinClubVoiceChannelError",
            set_join_club_voice_channel_error,
        )?
        .set_function("SetChannelJoinPending", set_channel_join_pending)
        .and_then(super::c_voice_chat_remote_voices::register_admin)
        .and_then(super::c_voice_chat_settings::forever::register_admin)
}

fn query_logged_in(state: &mut LuaState) -> LuaResult<u32> {
    let logged_in = borrow_state(state)?.voice_chat.logged_in;
    state.push(Val::Bool(logged_in));
    Ok(1)
}

/// VERIFIED (answer 647, L): 5 without a session, else 1 for a queued request, whose result comes as an event.
fn logout(state: &mut LuaState) -> LuaResult<u32> {
    const OPERATION_PENDING: f64 = 1.0;
    const CLIENT_NOT_LOGGED_IN: f64 = 5.0;
    let status = {
        let voice = &mut borrow_state_mut(state)?.voice_chat;
        voice.logout_requested = voice.logged_in;
        if voice.logged_in {
            OPERATION_PENDING
        } else {
            CLIENT_NOT_LOGGED_IN
        }
    };
    state.push(Val::Num(status));
    Ok(1)
}

/// INFERRED: the service ends each session that it is asked to end.
#[cfg(modern_retail_api)]
pub(crate) fn deliver_logout(state: &mut LuaState) -> LuaResult<()> {
    const SUCCESS: f64 = 0.0;
    {
        let voice = &mut borrow_state_mut(state)?.voice_chat;
        if !std::mem::take(&mut voice.logout_requested) {
            return Ok(());
        }
        voice.logged_in = false;
    }
    let arguments = [Val::Num(SUCCESS)];
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        "VOICE_CHAT_LOGOUT",
        &arguments,
    )
}

fn query_can_use_voice_chat(state: &mut LuaState) -> LuaResult<u32> {
    let can_use = borrow_state(state)?.voice_chat.can_use_voice_chat;
    state.push(Val::Bool(can_use));
    Ok(1)
}

fn set_can_use_voice_chat(state: &mut LuaState) -> LuaResult<u32> {
    let Val::Bool(can_use) = unwrap_secret(state, stack_val(state, 1))? else {
        return Err(runtime_error(
            "A_Admin.SetCanPlayerUseVoiceChat: expected boolean",
        ));
    };
    borrow_state_mut(state)?.voice_chat.can_use_voice_chat = can_use;
    Ok(0)
}

fn is_channel_join_pending(state: &mut LuaState) -> LuaResult<u32> {
    let key = pending_channel_join_key(state)?;
    let pending = borrow_state(state)?
        .voice_chat
        .pending_channel_joins
        .contains(&key);
    state.push(Val::Bool(pending));
    Ok(1)
}

fn set_channel_join_pending(state: &mut LuaState) -> LuaResult<u32> {
    let key = pending_channel_join_key(state)?;
    let pending = bool::from_stack(state, 4)?;
    let mut sim = borrow_state_mut(state)?;
    if pending {
        sim.voice_chat.pending_channel_joins.insert(key);
    } else {
        sim.voice_chat.pending_channel_joins.remove(&key);
    }
    Ok(0)
}

fn pending_channel_join_key(
    state: &mut LuaState,
) -> LuaResult<(i32, Option<String>, Option<String>)> {
    let channel_type = i32::from_stack(state, 1)?;
    let club_id = optional_string_arg(state, 2)?;
    let stream_id = optional_stream_id_arg(state, 3)?;
    Ok((channel_type, club_id, stream_id))
}

fn optional_string_arg(state: &mut LuaState, index: i32) -> LuaResult<Option<String>> {
    if matches!(stack_val(state, index), Val::Nil) {
        Ok(None)
    } else {
        String::from_stack(state, index).map(Some)
    }
}

/// `ClubStreamId` (VoiceChatDocumentation.lua:177) is an opaque string id.
/// String ids and integral numbers (1e7f03286e) both select it; a number is
/// compared as its decimal text, as Lua string coercion would produce.
pub(super) fn stream_id_arg(state: &LuaState, index: i32) -> LuaResult<String> {
    match Val::from_stack(state, index)? {
        Val::Num(n) if n.fract() == 0.0 => Ok(format!("{n:.0}")),
        _ => String::from_stack(state, index),
    }
}

fn optional_stream_id_arg(state: &mut LuaState, index: i32) -> LuaResult<Option<String>> {
    if matches!(stack_val(state, index), Val::Nil) {
        Ok(None)
    } else {
        stream_id_arg(state, index).map(Some)
    }
}

fn get_join_club_voice_channel_error(state: &mut LuaState) -> LuaResult<u32> {
    let club_id = String::from_stack(state, 1)?;
    let reason = borrow_state(state)?
        .voice_chat
        .join_club_voice_channel_errors
        .get(&club_id)
        .copied();
    state.push(reason.map_or(Val::Nil, |reason| Val::Num(f64::from(reason))));
    Ok(1)
}

fn set_join_club_voice_channel_error(state: &mut LuaState) -> LuaResult<u32> {
    let club_id = String::from_stack(state, 1)?;
    let value = unwrap_secret(state, stack_val(state, 2))?;
    let reason = match value {
        Val::Nil => None,
        _ => Some(i32::from_stack(state, 2)?),
    };
    let mut sim = borrow_state_mut(state)?;
    match reason {
        Some(reason) => {
            sim.voice_chat
                .join_club_voice_channel_errors
                .insert(club_id, reason);
        }
        None => {
            sim.voice_chat
                .join_club_voice_channel_errors
                .remove(&club_id);
        }
    }
    Ok(0)
}

/// Host observation for initial settings registration; no native login implied.
fn set_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.voice_chat.enabled = enabled;
    Ok(0)
}

/// Supplies the service connection read by `C_VoiceChat.IsVoiceChatConnected`.
/// It does not fire `VOICE_CHAT_CONNECTION_SUCCESS` or `VOICE_CHAT_ERROR`.
fn set_connected(state: &mut LuaState) -> LuaResult<u32> {
    let Val::Bool(connected) = unwrap_secret(state, stack_val(state, 1))? else {
        return Err(runtime_error(
            "A_Admin.SetVoiceChatConnected: expected boolean",
        ));
    };
    borrow_state_mut(state)?.voice_chat.connection_ready = connected;
    Ok(0)
}

fn set_logged_in(state: &mut LuaState) -> LuaResult<u32> {
    let Val::Bool(logged_in) = unwrap_secret(state, stack_val(state, 1))? else {
        return Err(runtime_error(
            "A_Admin.SetVoiceChatLoggedIn: expected boolean",
        ));
    };
    let mut sim = borrow_state_mut(state)?;
    sim.voice_chat.logged_in = logged_in;
    sim.voice_chat.connecting = false;
    Ok(0)
}

fn set_settings_access(state: &mut LuaState) -> LuaResult<u32> {
    let access = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.voice_chat.can_access_settings = Some(access);
    Ok(0)
}

// Retail VoiceChatDocumentation.lua:544–557; INFERRED explicit GUID observation.
#[cfg(not(feature = "client-wrath"))]
fn is_player_using_voice(state: &mut LuaState) -> LuaResult<u32> {
    let guid = super::c_player_info_guid::player_location::player_location_guid(state)?;
    let sim = borrow_state(state)?;
    let active = guid.is_some_and(|guid| sim.voice_active_guids.contains(&guid));
    drop(sim);
    state.push(Val::Bool(active));
    Ok(1)
}

fn set_player_using_voice(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    let active = bool::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    if active {
        sim.voice_active_guids.insert(guid);
    } else {
        sim.voice_active_guids.remove(&guid);
    }
    Ok(0)
}
