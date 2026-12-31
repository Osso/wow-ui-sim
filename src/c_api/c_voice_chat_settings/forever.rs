//! INFERRED local voice-session controls; no remote voice transport.
use crate::c_api::helpers::set_table_array;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set, val_to_string,
};
use crate::lua_api::state::VoiceChannel;
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};

#[derive(Debug, Clone, Default)]
pub struct VoiceSession {
    pub capture_listens_to_local_user: Option<bool>,
    pub discovery_pending: bool,
    pub silenced: bool,
    pub parental_muted: bool,
}

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    for (name, function) in [
        ("GetPushToTalkBinding", get_binding as rilua::RustFn),
        ("SetPushToTalkBinding", set_binding),
        ("DeactivateChannel", deactivate),
        ("LeaveChannel", leave),
        ("CreateChannel", create_channel),
        ("GetPTTButtonPressedState", push_to_talk_pressed),
        ("IsSpeakForMeAllowed", is_speak_for_me_allowed),
        ("RequestJoinChannelByChannelType", join_by_type),
        (
            "RequestJoinAndActivateCommunityStreamChannel",
            join_community_stream,
        ),
        ("Login", login),
        ("ShouldDiscoverChannels", should_discover),
        ("MarkChannelsDiscovered", mark_discovered),
        ("IsSilenced", is_silenced),
        ("IsParentalMuted", is_parental_muted),
    ] {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

pub(super) fn register_capture(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "ActivateChannel", activate)?;
    table_set_rust_fn_static(state, namespace, "BeginLocalCapture", begin_capture)?;
    table_set_rust_fn_static(state, namespace, "EndLocalCapture", end_capture)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    if ACTIVE == ClientProfile::Wrath {
        return Ok(builder);
    }
    builder
        .set_function("SetVoiceChannel", supply_channel)?
        .set_function("SetVoiceDiscoveryPending", supply_discovery)?
        .set_function("SetPushToTalkPressed", supply_push_to_talk)?
        .set_function("SetSpeakForMeAllowed", supply_speak_for_me_permission)?
        .set_function("SetVoiceMuteRestrictions", supply_mute_restrictions)
}

fn get_binding(state: &mut LuaState) -> LuaResult<u32> {
    let chord = borrow_state(state)?.cvars.get("VoicePushToTalkKeybind");
    let Some(chord) = chord.filter(|chord| !chord.is_empty()) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let table = create_table(state);
    state.push(table);
    for (index, key) in chord.split('-').enumerate() {
        let value = create_string(state, key);
        set_table_array(state, table, (index + 1) as i64, value);
    }
    Ok(1)
}

fn set_binding(state: &mut LuaState) -> LuaResult<u32> {
    let keys = read_keys(state)?;
    let chord = keys.join("-");
    borrow_state(state)?
        .cvars
        .set("VoicePushToTalkKeybind", &chord);
    Ok(0)
}

fn read_keys(state: &LuaState) -> LuaResult<Vec<String>> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let Val::Table(reference) = value else {
        return Err(runtime_error("SetPushToTalkBinding requires a key array"));
    };
    rilua::table_security::check_table_access(
        state,
        reference,
        None,
        rilua::table_security::TableAccess::Index,
    )?;
    let table = state
        .gc
        .tables
        .get(reference)
        .ok_or_else(|| runtime_error("key array collected"))?;
    let len = table.len(&state.gc.string_arena);
    (1..=len)
        .map(|index| {
            let value = table.get_int(index as i64);
            match value {
                Val::Str(_) => {
                    val_to_string(state, value).ok_or_else(|| runtime_error("invalid binding key"))
                }
                _ => Err(runtime_error("binding keys must be strings")),
            }
        })
        .collect()
}

fn supply_channel(state: &mut LuaState) -> LuaResult<u32> {
    let channel_id = i32::from_stack(state, 1)?;
    let channel_type = i32::from_stack(state, 2)?;
    let name = String::from_stack(state, 3)?;
    let channel = VoiceChannel {
        channel_id,
        channel_type,
        name,
        members: Vec::new(),
    };
    let mut sim = borrow_state_mut(state)?;
    sim.voice_chat
        .channels
        .retain(|row| row.channel_id != channel_id);
    sim.voice_chat.channels.push(channel);
    sim.voice_chat
        .pending_channel_joins
        .remove(&(channel_type, None, None));
    Ok(0)
}

fn activate(state: &mut LuaState) -> LuaResult<u32> {
    let channel = i32::from_stack(state, 1)?;
    activate_channel(state, channel)?;
    Ok(0)
}

fn activate_channel(state: &mut LuaState, channel: i32) -> LuaResult<()> {
    let previous = {
        let mut sim = borrow_state_mut(state)?;
        let voice = &mut sim.voice_chat;
        if voice.active_channel_id == Some(channel)
            || !voice.channels.iter().any(|row| row.channel_id == channel)
        {
            return Ok(());
        }
        voice.using = true;
        voice.active_channel_id.replace(channel)
    };
    if let Some(old) = previous {
        dispatch_event_now(
            state,
            "VOICE_CHAT_CHANNEL_DEACTIVATED",
            &[Val::Num(f64::from(old))],
        )?;
    }
    dispatch_event_now(
        state,
        "VOICE_CHAT_CHANNEL_ACTIVATED",
        &[Val::Num(f64::from(channel))],
    )
}

fn deactivate(state: &mut LuaState) -> LuaResult<u32> {
    let channel = i32::from_stack(state, 1)?;
    if borrow_state(state)?.voice_chat.active_channel_id == Some(channel) {
        clear_active_channel(state)?;
    }
    Ok(0)
}

/// INFERRED: a left channel is deactivated first, then removed.
fn leave(state: &mut LuaState) -> LuaResult<u32> {
    let channel = i32::from_stack(state, 1)?;
    if borrow_state(state)?.voice_chat.active_channel_id == Some(channel) {
        clear_active_channel(state)?;
    }
    let joined = {
        let mut sim = borrow_state_mut(state)?;
        let channels = &mut sim.voice_chat.channels;
        let before = channels.len();
        channels.retain(|row| row.channel_id != channel);
        channels.len() != before
    };
    if joined {
        dispatch_event_now(
            state,
            "VOICE_CHAT_CHANNEL_REMOVED",
            &[Val::Num(f64::from(channel))],
        )?;
    }
    Ok(0)
}

fn push_to_talk_pressed(state: &mut LuaState) -> LuaResult<u32> {
    let pressed = borrow_state(state)?.voice_chat.push_to_talk_pressed;
    state.push(pressed.map_or(Val::Nil, Val::Bool));
    Ok(1)
}

fn supply_push_to_talk(state: &mut LuaState) -> LuaResult<u32> {
    let pressed = bool::from_stack(state, 1)?;
    let previous = borrow_state_mut(state)?
        .voice_chat
        .push_to_talk_pressed
        .replace(pressed);
    if previous != Some(pressed) {
        dispatch_event_now(
            state,
            "VOICE_CHAT_PTT_BUTTON_PRESSED_STATE_CHANGED",
            &[Val::Bool(pressed)],
        )?;
    }
    Ok(0)
}

fn is_speak_for_me_allowed(state: &mut LuaState) -> LuaResult<u32> {
    let allowed = borrow_state(state)?.voice_chat.is_speak_for_me_allowed;
    state.push(Val::Bool(allowed));
    Ok(1)
}

fn supply_speak_for_me_permission(state: &mut LuaState) -> LuaResult<u32> {
    let allowed = bool::from_stack(state, 1)?;
    let previous = {
        let mut sim = borrow_state_mut(state)?;
        std::mem::replace(&mut sim.voice_chat.is_speak_for_me_allowed, allowed)
    };
    if previous != allowed {
        dispatch_event_now(state, "VOICE_CHAT_SPEAK_FOR_ME_FEATURE_STATUS_UPDATED", &[])?;
    }
    Ok(0)
}

fn clear_active_channel(state: &mut LuaState) -> LuaResult<()> {
    let old = {
        let mut sim = borrow_state_mut(state)?;
        sim.voice_chat.using = false;
        sim.voice_chat.active_channel_id.take()
    };
    if let Some(channel) = old {
        dispatch_event_now(
            state,
            "VOICE_CHAT_CHANNEL_DEACTIVATED",
            &[Val::Num(f64::from(channel))],
        )?;
    }
    Ok(())
}

fn join_by_type(state: &mut LuaState) -> LuaResult<u32> {
    let kind = i32::from_stack(state, 1)?;
    let activate = Option::<bool>::from_stack(state, 2)?.unwrap_or(false);
    let channel = borrow_state(state)?
        .voice_chat
        .channels
        .iter()
        .find(|row| row.channel_type == kind)
        .map(|row| row.channel_id);
    if let Some(channel) = channel {
        if activate {
            activate_channel(state, channel)?;
        }
    } else {
        borrow_state_mut(state)?
            .voice_chat
            .pending_channel_joins
            .insert((kind, None, None));
    }
    Ok(0)
}

/// The join stays pending: only a voice server can answer it.
fn join_community_stream(state: &mut LuaState) -> LuaResult<u32> {
    /// `Enum.ChatChannelType.Communities`.
    const COMMUNITIES: i32 = 4;
    let club = String::from_stack(state, 1)?;
    let stream = crate::c_api::c_voice_chat_login::stream_id_arg(state, 2)?;
    borrow_state_mut(state)?
        .voice_chat
        .pending_channel_joins
        .insert((COMMUNITIES, Some(club), Some(stream)));
    Ok(0)
}

/// VERIFIED (clean-room answer 508): without a voice login the call sends
/// `VOICE_CHAT_ERROR(0, 18)`, forgets the pending joins and returns 18. Forever also ends the
/// capture. INFERRED: with a login the request waits for the voice server.
fn create_channel(state: &mut LuaState) -> LuaResult<u32> {
    let _name = String::from_stack(state, 1)?;
    let logged_in = borrow_state(state)?.voice_chat.logged_in;
    let status = if logged_in {
        OPERATION_PENDING
    } else {
        refuse_channel(state)?;
        DISABLED
    };
    state.push(Val::Num(status));
    Ok(1)
}

fn refuse_channel(state: &mut LuaState) -> LuaResult<()> {
    let error = [Val::Num(0.0), Val::Num(DISABLED)];
    dispatch_event_now(state, "VOICE_CHAT_ERROR", &error)?;
    borrow_state_mut(state)?
        .voice_chat
        .pending_channel_joins
        .clear();
    #[cfg(feature = "client-wowforever")]
    end_capture(state)?;
    Ok(())
}

// VoiceChatDocumentation.lua:1447-1465 (Forever VoiceChatStatusCode enum).
const OPERATION_PENDING: f64 = 1.0;
const ALREADY_LOGGED_IN: f64 = 6.0;
const DISABLED: f64 = 18.0;
fn login(state: &mut LuaState) -> LuaResult<u32> {
    let _channel_type = Option::<i32>::from_stack(state, 1)?;
    let status = {
        let mut sim = borrow_state_mut(state)?;
        let voice = &mut sim.voice_chat;
        if !voice.enabled {
            DISABLED
        } else if voice.logged_in {
            ALREADY_LOGGED_IN
        } else {
            voice.connecting = true;
            OPERATION_PENDING
        }
    };
    state.push(Val::Num(status));
    Ok(1)
}

fn begin_capture(state: &mut LuaState) -> LuaResult<u32> {
    let listens = bool::from_stack(state, 1)?;
    let previous = borrow_state_mut(state)?
        .voice_chat
        .forever_session
        .capture_listens_to_local_user
        .replace(listens);
    if previous.is_none() {
        clear_active_channel(state)?;
        dispatch_event_now(state, "VOICE_CHAT_AUDIO_CAPTURE_STARTED", &[])?;
    }
    Ok(0)
}

fn end_capture(state: &mut LuaState) -> LuaResult<u32> {
    let previous = borrow_state_mut(state)?
        .voice_chat
        .forever_session
        .capture_listens_to_local_user
        .take();
    if previous.is_some() {
        dispatch_event_now(state, "VOICE_CHAT_AUDIO_CAPTURE_STOPPED", &[])?;
    }
    Ok(0)
}

fn supply_discovery(state: &mut LuaState) -> LuaResult<u32> {
    let pending = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .voice_chat
        .forever_session
        .discovery_pending = pending;
    Ok(0)
}

fn should_discover(state: &mut LuaState) -> LuaResult<u32> {
    let pending = borrow_state(state)?
        .voice_chat
        .forever_session
        .discovery_pending;
    state.push(Val::Bool(pending));
    Ok(1)
}

fn mark_discovered(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?
        .voice_chat
        .forever_session
        .discovery_pending = false;
    Ok(0)
}

pub(crate) fn project_forever_voice_channel(
    state: &mut LuaState,
    row: Val,
    channel: &VoiceChannel,
    active: Option<i32>,
) {
    let name = create_string(state, &channel.name);
    table_set(state, row, "name", name);
    let is_active = active == Some(channel.channel_id);
    table_set(state, row, "isActive", Val::Bool(is_active));
    let list = create_table(state);
    table_set(state, row, "members", list);
    for (index, member) in channel.members.iter().enumerate() {
        let entry = create_table(state);
        set_table_array(state, list, (index + 1) as i64, entry);
        project_member(state, entry, member);
    }
}

fn project_member(state: &mut LuaState, entry: Val, member: &crate::lua_api::state::VoiceMember) {
    let name = create_string(state, &member.name);
    table_set(state, entry, "name", name);
    table_set(
        state,
        entry,
        "memberID",
        Val::Num(f64::from(member.member_id)),
    );
    table_set(state, entry, "isActive", Val::Bool(true));
    table_set(
        state,
        entry,
        "isSpeaking",
        Val::Bool(member.is_active_speaker),
    );
}

fn supply_mute_restrictions(state: &mut LuaState) -> LuaResult<u32> {
    let silenced = bool::from_stack(state, 1)?;
    let parental_muted = bool::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    sim.voice_chat.forever_session.silenced = silenced;
    sim.voice_chat.forever_session.parental_muted = parental_muted;
    Ok(0)
}

fn is_silenced(state: &mut LuaState) -> LuaResult<u32> {
    let silenced = borrow_state(state)?.voice_chat.forever_session.silenced;
    state.push(Val::Bool(silenced));
    Ok(1)
}

fn is_parental_muted(state: &mut LuaState) -> LuaResult<u32> {
    let muted = borrow_state(state)?
        .voice_chat
        .forever_session
        .parental_muted;
    state.push(Val::Bool(muted));
    Ok(1)
}
