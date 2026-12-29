//! Member identity and per-player controls for supplied voice channel snapshots.
use super::VoiceMember;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set,
};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::table_security::{
    wrap_host_secret_bool, wrap_host_secret_number, wrap_host_secret_string,
};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    if !matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        return Ok(());
    }
    let namespace = crate::c_api::ensure_namespace(state, "C_VoiceChat")?;
    table_set_rust_fn_static(state, namespace, "GetMemberGUID", get_guid)?;
    table_set_rust_fn_static(state, namespace, "GetMemberID", get_id)?;
    table_set_rust_fn_static(state, namespace, "GetMemberInfo", get_info)?;
    table_set_rust_fn_static(state, namespace, "GetMemberName", get_name)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetLocalPlayerActiveChannelMemberInfo",
        local_active_info,
    )?;
    #[cfg(modern_retail_api)]
    table_set_rust_fn_static(state, namespace, "SetPortraitTexture", set_portrait)?;
    table_set_rust_fn_static(state, namespace, "GetLocalPlayerMemberID", local_id)?;
    table_set_rust_fn_static(state, namespace, "IsMemberLocalPlayer", is_local)?;
    table_set_rust_fn_static(state, namespace, "IsMemberSilenced", is_silenced)?;
    table_set_rust_fn_static(state, namespace, "GetMemberVolume", get_volume)?;
    table_set_rust_fn_static(state, namespace, "SetMemberVolume", set_volume)?;
    table_set_rust_fn_static(state, namespace, "IsMemberMuted", is_muted)?;
    table_set_rust_fn_static(state, namespace, "IsMemberMutedForAll", is_muted_for_all)?;
    table_set_rust_fn_static(state, namespace, "SetMemberMuted", set_mute)?;
    table_set_rust_fn_static(state, namespace, "ToggleMemberMuted", toggle_mute)
}

fn member(state: &LuaState) -> LuaResult<Option<VoiceMember>> {
    find_member(state, 1, 2)
}

fn find_member(
    state: &LuaState,
    member_index: i32,
    channel_index: i32,
) -> LuaResult<Option<VoiceMember>> {
    let id = u32::from_stack(state, member_index)?;
    let channel = u32::from_stack(state, channel_index)?;
    let sim = borrow_state(state)?;
    Ok(sim
        .voice_channels
        .iter()
        .find(|row| row.channel_id == channel)
        .and_then(|row| row.members.iter().find(|member| member.member_id == id))
        .cloned())
}

/// `SetPortraitTexture(textureObject, memberID, channelID)`.
/// VERIFIED (clean-room answer 508): an unknown member leaves the texture as it is.
/// INFERRED: a member without a unit gets the unknown portrait.
#[cfg(modern_retail_api)]
fn set_portrait(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::globals::real::portraits::{apply_portrait_file, apply_unit_portrait};
    use crate::lua_api::globals::utility_system_spell::guid_unit_token;
    let texture = crate::lua_bridge::stack_val(state, 1);
    let Some(member) = find_member(state, 2, 3)? else {
        return Ok(0);
    };
    match guid_unit_token(state, &member.guid) {
        Some(unit) => apply_unit_portrait(state, texture, &unit),
        None => apply_portrait_file(state, texture, None),
    }
}

fn lookup_id(
    state: &LuaState,
    channel: u32,
    predicate: impl Fn(&VoiceMember) -> bool,
) -> LuaResult<Option<u32>> {
    let sim = borrow_state(state)?;
    Ok(sim
        .voice_channels
        .iter()
        .find(|row| row.channel_id == channel)
        .and_then(|row| row.members.iter().find(|member| predicate(member)))
        .map(|member| member.member_id))
}

fn publish_number(state: &mut LuaState, number: Option<f64>, restricted: bool) -> LuaResult<u32> {
    let value = match number {
        Some(number) if restricted => wrap_host_secret_number(state, number),
        Some(number) => Val::Num(number),
        None => Val::Nil,
    };
    state.push(value);
    Ok(1)
}

fn publish_string(state: &mut LuaState, text: Option<String>) -> LuaResult<u32> {
    let restricted = borrow_state(state)?.chat_messaging_lockdown;
    let value = match text {
        Some(text) if restricted => wrap_host_secret_string(state, &text),
        Some(text) => create_string(state, &text),
        None => Val::Nil,
    };
    state.push(value);
    Ok(1)
}

fn get_guid(state: &mut LuaState) -> LuaResult<u32> {
    let guid = member(state)?
        .map(|member| member.guid)
        .ok_or_else(|| runtime_error("Unknown voice member"))?;
    publish_string(state, Some(guid))
}

fn get_name(state: &mut LuaState) -> LuaResult<u32> {
    let name = member(state)?.map(|member| member.name);
    publish_string(state, name)
}

fn get_id(state: &mut LuaState) -> LuaResult<u32> {
    let channel = u32::from_stack(state, 1)?;
    let guid = String::from_stack(state, 2)?;
    let id = lookup_id(state, channel, |member| member.guid == guid)?.map(f64::from);
    let restricted = borrow_state(state)?.chat_messaging_lockdown;
    publish_number(state, id, restricted)
}

fn local_id(state: &mut LuaState) -> LuaResult<u32> {
    let channel = u32::from_stack(state, 1)?;
    let id = lookup_id(state, channel, |member| member.is_local_player)?.map(f64::from);
    publish_number(state, id, false)
}

fn is_local(state: &mut LuaState) -> LuaResult<u32> {
    let value = member(state)?.is_some_and(|member| member.is_local_player);
    state.push(Val::Bool(value));
    Ok(1)
}

fn is_silenced(state: &mut LuaState) -> LuaResult<u32> {
    let restricted = borrow_state(state)?.chat_messaging_lockdown;
    let value = match member(state)? {
        Some(member) if restricted => wrap_host_secret_bool(state, member.is_silenced),
        Some(member) => Val::Bool(member.is_silenced),
        None => Val::Nil,
    };
    state.push(value);
    Ok(1)
}

fn get_info(state: &mut LuaState) -> LuaResult<u32> {
    let member = member(state)?;
    push_member(state, member)
}

/// The player in the active channel; nil without an active channel.
fn local_active_info(state: &mut LuaState) -> LuaResult<u32> {
    let member = {
        let sim = borrow_state(state)?;
        let active = sim.voice_channels.iter().find(|channel| channel.is_active);
        active
            .and_then(|channel| channel.members.iter().find(|row| row.is_local_player))
            .cloned()
    };
    push_member(state, member)
}

fn push_member(state: &mut LuaState, member: Option<VoiceMember>) -> LuaResult<u32> {
    let Some(member) = member else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let restricted = borrow_state(state)?.chat_messaging_lockdown;
    let row = create_table(state);
    state.push(row);
    if restricted {
        write_restricted_member(state, row, &member);
    } else {
        super::write_member(state, row, &member);
    }
    Ok(1)
}

fn write_restricted_member(state: &mut LuaState, row: Val, member: &VoiceMember) {
    for (key, number) in [
        ("memberID", f64::from(member.member_id)),
        ("energy", member.energy),
    ] {
        let value = wrap_host_secret_number(state, number);
        table_set(state, row, key, value);
    }
    for (key, flag) in [
        ("isActive", member.is_active),
        ("isSpeaking", member.is_speaking),
        ("isMutedForAll", member.is_muted_for_all),
        ("isSilenced", member.is_silenced),
        ("isMutedForMe", member.is_muted_for_me),
    ] {
        let value = wrap_host_secret_bool(state, flag);
        table_set(state, row, key, value);
    }
    let name = wrap_host_secret_string(state, &member.name);
    table_set(state, row, "name", name);
}

fn by_location(state: &mut LuaState) -> LuaResult<Option<VoiceMember>> {
    let Some(guid) =
        crate::c_api::c_player_info_guid::player_location::player_location_guid(state)?
    else {
        return Ok(None);
    };
    Ok(borrow_state(state)?
        .voice_channels
        .iter()
        .flat_map(|channel| &channel.members)
        .find(|member| member.guid == guid)
        .cloned())
}

fn get_volume(state: &mut LuaState) -> LuaResult<u32> {
    let volume = by_location(state)?.map(|member| member.volume);
    publish_number(state, volume, false)
}

fn is_muted(state: &mut LuaState) -> LuaResult<u32> {
    let value = by_location(state)?.map_or(Val::Nil, |member| Val::Bool(member.is_muted_for_me));
    state.push(value);
    Ok(1)
}

fn update_members(
    state: &mut LuaState,
    guid: &str,
    mut update: impl FnMut(&mut VoiceMember) -> bool,
) -> LuaResult<Vec<(u32, u32)>> {
    let mut sim = borrow_state_mut(state)?;
    let mut changed = Vec::new();
    for channel in &mut sim.voice_channels {
        for member in &mut channel.members {
            if member.guid == guid && update(member) {
                changed.push((member.member_id, channel.channel_id));
            }
        }
    }
    Ok(changed)
}

/// `IsMemberMutedForAll(memberID, channelID)`: nil for an unknown member (documented nilable).
fn is_muted_for_all(state: &mut LuaState) -> LuaResult<u32> {
    let value = member(state)?.map_or(Val::Nil, |member| Val::Bool(member.is_muted_for_all));
    state.push(value);
    Ok(1)
}

fn toggle_mute(state: &mut LuaState) -> LuaResult<u32> {
    let Some(member) = by_location(state)? else {
        return Ok(0);
    };
    mute_for_me(state, &member.guid, !member.is_muted_for_me)
}

/// `SetMemberMuted(playerLocation, muted)`. INFERRED: the same change and event as the toggle.
fn set_mute(state: &mut LuaState) -> LuaResult<u32> {
    let muted = bool::from_stack(state, 2)?;
    let Some(member) = by_location(state)? else {
        return Ok(0);
    };
    mute_for_me(state, &member.guid, muted)
}

fn mute_for_me(state: &mut LuaState, guid: &str, muted: bool) -> LuaResult<u32> {
    let changed = update_members(state, guid, |member| {
        let old = std::mem::replace(&mut member.is_muted_for_me, muted);
        old != muted
    })?;
    for (member, channel) in changed {
        dispatch_event_now(
            state,
            "VOICE_CHAT_CHANNEL_MEMBER_MUTE_FOR_ME_CHANGED",
            &[
                Val::Num(f64::from(member)),
                Val::Num(f64::from(channel)),
                Val::Bool(muted),
            ],
        )?;
    }
    Ok(0)
}

fn set_volume(state: &mut LuaState) -> LuaResult<u32> {
    let volume = f64::from_stack(state, 2)?;
    if !(0.0..=100.0).contains(&volume) {
        return Err(runtime_error("Member volume must be a number in [0, 100]"));
    }
    let Some(member) = by_location(state)? else {
        return Ok(0);
    };
    let changed = update_members(state, &member.guid, |member| {
        let old = std::mem::replace(&mut member.volume, volume);
        old != volume
    })?;
    for (member, channel) in changed {
        volume_changed(state, member, channel, volume)?;
    }
    Ok(0)
}

fn volume_changed(state: &mut LuaState, member: u32, channel: u32, volume: f64) -> LuaResult<()> {
    let restricted = borrow_state(state)?.chat_messaging_lockdown;
    let values = [f64::from(member), f64::from(channel), volume];
    let args = values.map(|value| {
        let value = if restricted {
            wrap_host_secret_number(state, value)
        } else {
            Val::Num(value)
        };
        state.push(value);
        value
    });
    let result = dispatch_event_now(state, "VOICE_CHAT_CHANNEL_MEMBER_VOLUME_CHANGED", &args);
    state.top -= args.len();
    result
}
