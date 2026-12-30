//! Community preferences and lifecycle mutations backed by the club snapshot.
use super::club_members::{authorize_mutation, fire_club_event, read_club, string_arg, sync_guild};
use super::club_model::{Club, ClubState, MEMBER, Member, OWNER, Stream};
use super::club_self_invitations::{SelfInvitation, build_invitation};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, table_get};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val, runtime_error};
use std::collections::BTreeMap;
use std::time::{SystemTime, UNIX_EPOCH};

/// `ClubStreamType.Other`: the classic clients have no Discord stream type before it.
const CUSTOM_STREAM: u8 = if cfg!(classic_client_api) { 3 } else { 4 };
// ClubStreamNotificationFilter.None, Mention, All are 0, 1, 2.
const MAX_NOTIFICATION_FILTER: u8 = 2;

pub(super) fn supports_profile() -> bool {
    ACTIVE != ClientProfile::Wrath
}

pub(super) fn register(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    for (name, function) in [
        (
            "CreateStream",
            create_stream as fn(&mut LuaState) -> LuaResult<u32>,
        ),
        ("EditStream", edit_stream),
        ("DestroyStream", destroy_stream),
        (
            "AddClubStreamChatChannel",
            super::club_chat_channels::add_channel,
        ),
        (
            "SetClubStreamNotificationSettings",
            set_stream_notification_settings,
        ),
        ("SetSocialQueueingEnabled", set_social_queueing),
        ("SetFavorite", set_favorite),
        ("GetInvitationInfo", get_invitation_info),
        ("AcceptInvitation", accept_invitation),
        ("DeclineInvitation", decline_invitation),
        ("LeaveClub", leave_club),
        ("DestroyClub", destroy_club),
    ] {
        table_set_rust_fn_static(state, table, name, function)?;
    }
    Ok(())
}

fn read_favorite_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn read_stream_timestamp() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_micros() as u64
}

pub(super) fn stream_id_arg(state: &mut LuaState) -> LuaResult<u64> {
    let id = f64::from_stack(state, 2)?;
    if !id.is_finite() || id < 0.0 || id.fract() != 0.0 {
        return Err(runtime_error("stream ID must be a nonnegative integer"));
    }
    Ok(id as u64)
}

fn managed_club(state: &mut LuaState, privilege: &str) -> LuaResult<Option<Club>> {
    if !authorize_mutation(state)? {
        return Ok(None);
    }
    Ok(read_club(state)?.filter(|club| club.privilege(privilege)))
}

fn stream_event(state: &mut LuaState, event: &str, club_id: &str, stream_id: u64) {
    let club = create_string(state, club_id);
    fire_named_event_state(state, event, &[club, Val::Num(stream_id as f64)]);
}

fn create_stream(state: &mut LuaState) -> LuaResult<u32> {
    let Some(club) = managed_club(state, "canCreateStream")? else {
        return Ok(0);
    };
    let name = String::from_stack(state, 2)?;
    let subject = String::from_stack(state, 3)?;
    let officers_only = bool::from_stack(state, 4)?;
    let id = {
        let mut sim = borrow_state_mut(state)?;
        let id = sim.clubs.allocate_stream_id(&club);
        let stream = new_stream(id, name, subject, officers_only);
        sim.clubs
            .clubs
            .get_mut(&club.id)
            .unwrap()
            .streams
            .push(stream);
        id
    };
    stream_event(state, "CLUB_STREAM_ADDED", &club.id, id);
    Ok(0)
}

fn new_stream(id: u64, name: String, subject: String, officers_only: bool) -> Stream {
    Stream {
        id,
        name,
        subject,
        stream_type: CUSTOM_STREAM,
        leaders_and_moderators_only: officers_only,
        creation_time: read_stream_timestamp(),
        notification_filter: None,
        last_read_time: None,
    }
}

fn edit_stream(state: &mut LuaState) -> LuaResult<u32> {
    let Some(club) = managed_club(state, "canSetStreamName")? else {
        return Ok(0);
    };
    let stream_id = stream_id_arg(state)?;
    let name = Option::<String>::from_stack(state, 3)?;
    let subject = Option::<String>::from_stack(state, 4)?;
    let access = Option::<bool>::from_stack(state, 5)?;
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let stream = sim.clubs.clubs.get_mut(&club.id).and_then(|club| {
            club.streams
                .iter_mut()
                .find(|stream| stream.id == stream_id && stream.stream_type == CUSTOM_STREAM)
        });
        if let Some(stream) = stream {
            apply_stream_edits(stream, name, subject, access);
            true
        } else {
            false
        }
    };
    if changed {
        stream_event(state, "CLUB_STREAM_UPDATED", &club.id, stream_id);
    }
    Ok(0)
}

fn apply_stream_edits(
    stream: &mut Stream,
    name: Option<String>,
    subject: Option<String>,
    access: Option<bool>,
) {
    if let Some(name) = name {
        stream.name = name;
    }
    if let Some(subject) = subject {
        stream.subject = subject;
    }
    if let Some(access) = access {
        stream.leaders_and_moderators_only = access;
    }
}

fn destroy_stream(state: &mut LuaState) -> LuaResult<u32> {
    let Some(club) = managed_club(state, "canDestroyStream")? else {
        return Ok(0);
    };
    let id = stream_id_arg(state)?;
    if !club
        .streams
        .iter()
        .any(|stream| stream.id == id && stream.stream_type == CUSTOM_STREAM)
    {
        return Ok(0);
    }
    remove_stream(state, &club.id, id)?;
    stream_event(state, "CLUB_STREAM_REMOVED", &club.id, id);
    super::club_chat_channels::remove_channels(state, &club.id, Some(id))?;
    Ok(0)
}

fn remove_stream(state: &LuaState, club_id: &str, id: u64) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    let clubs = &mut sim.clubs;
    clubs
        .clubs
        .get_mut(club_id)
        .unwrap()
        .streams
        .retain(|stream| stream.id != id);
    let key = (club_id.to_string(), id);
    clubs.focused_streams.remove(&key);
    clubs.unsubscribed_streams.remove(&key);
    if clubs.auto_advance_stream.as_ref() == Some(&key) {
        clubs.auto_advance_stream = None;
    }
    Ok(())
}

fn read_notification_settings(state: &mut LuaState) -> LuaResult<BTreeMap<u64, u8>> {
    let table = stack_val(state, 2);
    let Val::Table(reference) = table else {
        return Err(runtime_error("expected notification settings table"));
    };
    let count = state
        .gc
        .tables
        .get(reference)
        .map_or(0, |table| table.len(&state.gc.string_arena));
    (1..=count)
        .map(|index| read_notification_setting(state, table, index))
        .collect()
}

fn read_notification_setting(
    state: &mut LuaState,
    table: Val,
    index: usize,
) -> LuaResult<(u64, u8)> {
    let row = state.gettable(table, Val::Num(index as f64))?;
    let (Val::Num(id), Val::Num(filter)) = (
        table_get(state, row, "streamId"),
        table_get(state, row, "filter"),
    ) else {
        return Err(runtime_error(
            "notification settings require streamId and filter",
        ));
    };
    let valid_id = id.is_finite() && id >= 0.0 && id.fract() == 0.0;
    let valid_filter =
        (0.0..=f64::from(MAX_NOTIFICATION_FILTER)).contains(&filter) && filter.fract() == 0.0;
    if !valid_id || !valid_filter {
        return Err(runtime_error("invalid stream ID or notification filter"));
    }
    Ok((id as u64, filter as u8))
}

fn set_stream_notification_settings(state: &mut LuaState) -> LuaResult<u32> {
    let club_id = string_arg(state, 1)?;
    let settings = read_notification_settings(state)?;
    sync_guild(state)?;
    let mut sim = borrow_state_mut(state)?;
    if sim.clubs.initialized
        && let Some(club) = sim.clubs.clubs.get_mut(&club_id)
    {
        for stream in &mut club.streams {
            if let Some(filter) = settings.get(&stream.id) {
                stream.notification_filter = Some(*filter);
            }
        }
    }
    Ok(0)
}

fn set_social_queueing(state: &mut LuaState) -> LuaResult<u32> {
    let id = string_arg(state, 1)?;
    let enabled = bool::from_stack(state, 2)?;
    if read_club(state)?.is_none() {
        return Ok(0);
    }
    borrow_state_mut(state)?
        .clubs
        .metadata
        .entry(id.clone())
        .or_default()
        .social_queueing = Some(enabled);
    fire_club_event(state, "CLUB_UPDATED", &id);
    Ok(0)
}

fn set_favorite(state: &mut LuaState) -> LuaResult<u32> {
    let id = string_arg(state, 1)?;
    let favorite = bool::from_stack(state, 2)?;
    if read_club(state)?.is_none() {
        return Ok(0);
    }
    borrow_state_mut(state)?
        .clubs
        .metadata
        .entry(id.clone())
        .or_default()
        .favorite_time = favorite.then(read_favorite_timestamp);
    fire_club_event(state, "CLUB_UPDATED", &id);
    Ok(0)
}

fn get_invitation_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = string_arg(state, 1)?;
    let invitation = {
        let sim = borrow_state(state)?;
        sim.clubs
            .initialized
            .then(|| {
                sim.clubs
                    .self_invitations
                    .iter()
                    .find(|invitation| invitation.club.id == id)
                    .cloned()
            })
            .flatten()
    };
    let row = invitation
        .as_ref()
        .map(|invitation| build_invitation(state, invitation))
        .unwrap_or(Val::Nil);
    state.push(row);
    Ok(1)
}

fn take_invitation(state: &mut LuaState) -> LuaResult<Option<SelfInvitation>> {
    let id = string_arg(state, 1)?;
    if !authorize_mutation(state)? {
        return Ok(None);
    }
    let mut sim = borrow_state_mut(state)?;
    let invitations = &mut sim.clubs.self_invitations;
    Ok(invitations
        .iter()
        .position(|invitation| invitation.club.id == id)
        .map(|index| invitations.remove(index)))
}

fn invitation_removed(state: &mut LuaState, invitation: &SelfInvitation) {
    let id = create_string(state, &invitation.id);
    fire_named_event_state(state, "CLUB_INVITATION_REMOVED_FOR_SELF", &[id]);
}

fn accept_invitation(state: &mut LuaState) -> LuaResult<u32> {
    let Some(invitation) = take_invitation(state)? else {
        return Ok(0);
    };
    let joined = {
        let mut sim = borrow_state_mut(state)?;
        let name = sim.player.name.clone();
        join_invited_club(&mut sim.clubs, &invitation, &name)
    };
    invitation_removed(state, &invitation);
    if joined {
        fire_club_event(state, "CLUB_ADDED", &invitation.club.id);
    }
    Ok(0)
}

fn join_invited_club(
    clubs: &mut ClubState,
    invitation: &SelfInvitation,
    player_name: &str,
) -> bool {
    let info = &invitation.club;
    if clubs.clubs.contains_key(&info.id) {
        return false;
    }
    let self_id = clubs.allocate_id("member");
    let members = invited_roster(invitation, player_name, &self_id);
    clubs.metadata.entry(info.id.clone()).or_default().broadcast = info.broadcast.clone();
    clubs.clubs.insert(
        info.id.clone(),
        Club {
            id: info.id.clone(),
            name: info.name.clone(),
            description: info.description.clone(),
            club_type: info.club_type,
            avatar_id: info.avatar_id,
            members,
            candidates: Default::default(),
            invitations: Vec::new(),
            streams: Vec::new(),
        },
    );
    true
}

fn invited_roster(invitation: &SelfInvitation, player_name: &str, self_id: &str) -> Vec<Member> {
    let mut members = vec![
        Member::new(self_id, player_name, MEMBER, true),
        invitation.inviter.clone(),
    ];
    for leader in &invitation.leaders {
        if !members.iter().any(|member| member.id == leader.id) {
            members.push(leader.clone());
        }
    }
    members
}

fn decline_invitation(state: &mut LuaState) -> LuaResult<u32> {
    if let Some(invitation) = take_invitation(state)? {
        invitation_removed(state, &invitation);
    }
    Ok(0)
}

fn destroy_club(state: &mut LuaState) -> LuaResult<u32> {
    if let Some(club) = managed_club(state, "canDestroy")? {
        remove_club(state, &club.id)?;
    }
    Ok(0)
}

fn leave_club(state: &mut LuaState) -> LuaResult<u32> {
    if !authorize_mutation(state)? {
        return Ok(0);
    }
    let Some(club) = read_club(state)? else {
        return Ok(0);
    };
    if club.management_role().is_some_and(|role| role != OWNER) {
        remove_club(state, &club.id)?;
    }
    Ok(0)
}

fn remove_club(state: &mut LuaState, id: &str) -> LuaResult<()> {
    {
        let mut sim = borrow_state_mut(state)?;
        let clubs = &mut sim.clubs;
        clubs.clubs.remove(id);
        clubs.metadata.remove(id);
        clubs.tickets.remove_club(id);
        clubs.focused_streams.retain(|(club, _)| club != id);
        clubs.unsubscribed_streams.retain(|(club, _)| club != id);
        if clubs
            .auto_advance_stream
            .as_ref()
            .is_some_and(|(club, _)| club == id)
        {
            clubs.auto_advance_stream = None;
        }
        if clubs.presence_subscription.as_deref() == Some(id) {
            clubs.presence_subscription = None;
        }
        if clubs.flushed_presence_subscription.as_deref() == Some(id) {
            clubs.flushed_presence_subscription = None;
        }
    }
    fire_club_event(state, "CLUB_REMOVED", id);
    // Original ChatFrame cleanup queries channel IDs during CLUB_REMOVED.
    super::club_chat_channels::remove_channels(state, id, None)
}
