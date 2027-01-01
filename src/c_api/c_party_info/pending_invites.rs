//! INFERRED pending invite-confirmation state (native evidence requested as R88cf).

use std::collections::HashSet;

use crate::c_api::helpers::{ensure_namespace, set_table_array};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set,
};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use serde::Deserialize;

#[derive(Clone, Debug, Default)]
pub(crate) struct PendingInviteConfirmations {
    invites: Vec<PendingInviteConfirmation>,
    #[cfg(any(modern_retail_api, classic_client_api))]
    pub(super) outgoing: Option<super::outgoing_invites::OutgoingInvite>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PendingInviteConfirmation {
    id: String,
    #[serde(default)]
    confirmation_type: i32,
    #[serde(default)]
    name: String,
    #[serde(default)]
    guid: String,
    #[cfg(modern_retail_api)]
    #[serde(default)]
    roles_invalid: bool,
    /// Role tokens the applicant selected: TANK, HEALER, DAMAGER.
    #[cfg(classic_client_api)]
    #[serde(default)]
    roles: Vec<String>,
    #[serde(default)]
    will_convert_to_raid: bool,
    level: Option<i32>,
    spec: Option<i32>,
    item_level: Option<f64>,
    #[serde(default)]
    is_cross_faction: bool,
    player_faction_group: Option<String>,
    localized_faction: Option<String>,
    #[serde(default)]
    invalid_queues: Vec<InvalidQueueInfo>,
    #[serde(default)]
    referral: InviteReferralInfo,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct InvalidQueueInfo {
    queue_type: Option<String>,
    map_name: Option<String>,
    battlefield_type: Option<String>,
    team_size: Option<i32>,
    is_brawl: Option<bool>,
    #[serde(default)]
    lfg_ids: Vec<i32>,
    lfg_list_id: Option<i64>,
    activity_id: Option<i64>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct InviteReferralInfo {
    guid: Option<String>,
    name: Option<String>,
    relationship: Option<i32>,
    #[serde(default)]
    is_quick_join: bool,
    club_id: Option<i64>,
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_PartyInfo")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetInviteConfirmationInvalidQueues",
        get_invalid_queues,
    )?;
    // The classic InviteConfirmationDialog.lua:16 calls the referral query as a global.
    let referral_owner = if crate::client_profile::ACTIVE.is_classic() {
        state.global
    } else {
        namespace
    };
    table_set_rust_fn_static(
        state,
        referral_owner,
        "GetInviteReferralInfo",
        get_referral_info,
    )?;
    register_confirmation_globals(state)
}

fn register_confirmation_globals(state: &mut LuaState) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        state.global,
        "GetNextPendingInviteConfirmation",
        next_pending,
    )?;
    #[cfg(modern_retail_api)]
    table_set_rust_fn_static(
        state,
        state.global,
        "GetPendingInviteConfirmations",
        all_pending,
    )?;
    table_set_rust_fn_static(
        state,
        state.global,
        "GetInviteConfirmationInfo",
        confirmation_info,
    )?;
    table_set_rust_fn_static(
        state,
        state.global,
        "RespondToInviteConfirmation",
        respond_to_invite_confirmation,
    )
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetPendingInviteConfirmations", set_pending_invites)
}

fn set_pending_invites(state: &mut LuaState) -> LuaResult<u32> {
    let input = String::from_stack(state, 1)?;
    let invites: Vec<PendingInviteConfirmation> = serde_json::from_str(&input)
        .map_err(|_| runtime_error("SetPendingInviteConfirmations requires a JSON array"))?;
    validate_invites(&invites)?;
    let event_count = invites.len();
    borrow_state_mut(state)?.party_invite_confirmations.invites = invites;
    for _ in 0..event_count {
        crate::lua_api::globals::state_backed_queries::dispatch_event_now(
            state,
            "GROUP_INVITE_CONFIRMATION",
            &[],
        )?;
    }
    Ok(0)
}

fn validate_invites(invites: &[PendingInviteConfirmation]) -> LuaResult<()> {
    let mut ids = HashSet::new();
    for invite in invites {
        if invite.id.is_empty() || !ids.insert(&invite.id) {
            return Err(runtime_error(
                "pending invite ids must be non-empty and unique",
            ));
        }
    }
    Ok(())
}

/// The IDs of all open confirmations (clean-room answer 651l).
#[cfg(modern_retail_api)]
fn all_pending(state: &mut LuaState) -> LuaResult<u32> {
    let ids: Vec<_> = {
        let sim = borrow_state(state)?;
        let invites = &sim.party_invite_confirmations.invites;
        invites.iter().map(|invite| invite.id.clone()).collect()
    };
    let list = crate::lua_api::methods::create_table(state);
    state.push(list);
    for (index, id) in ids.iter().enumerate() {
        let id = create_string(state, id);
        crate::c_api::helpers::set_table_array(state, list, index as i64 + 1, id);
    }
    Ok(1)
}

fn next_pending(state: &mut LuaState) -> LuaResult<u32> {
    let invite_id = borrow_state(state)?
        .party_invite_confirmations
        .invites
        .first()
        .map(|invite| invite.id.clone());
    if let Some(invite_id) = invite_id {
        let value = create_string(state, &invite_id);
        state.push(value);
        Ok(1)
    } else {
        Ok(0)
    }
}

fn confirmation_info(state: &mut LuaState) -> LuaResult<u32> {
    let invite_id = String::from_stack(state, 1)?;
    let Some(invite) = find_invite(state, &invite_id)? else {
        return Ok(0);
    };
    push_confirmation_info(state, &invite);
    Ok(11)
}

fn push_confirmation_info(state: &mut LuaState, invite: &PendingInviteConfirmation) {
    state.push(Val::Num(f64::from(invite.confirmation_type)));
    push_string(state, &invite.name);
    push_string(state, &invite.guid);
    push_roles(state, invite);
    state.push(Val::Bool(invite.will_convert_to_raid));
    push_optional_i32(state, invite.level);
    push_optional_i32(state, invite.spec);
    push_optional_f64(state, invite.item_level);
    state.push(Val::Bool(invite.is_cross_faction));
    push_optional_string(state, invite.player_faction_group.as_deref());
    push_optional_string(state, invite.localized_faction.as_deref());
}

#[cfg(modern_retail_api)]
fn push_roles(state: &mut LuaState, invite: &PendingInviteConfirmation) {
    state.push(Val::Bool(invite.roles_invalid));
}

/// The classic GameDialogDefs.lua:439 indexes a table by role token.
#[cfg(classic_client_api)]
fn push_roles(state: &mut LuaState, invite: &PendingInviteConfirmation) {
    let roles = create_table(state);
    for role in &invite.roles {
        table_set(state, roles, role, Val::Bool(true));
    }
    state.push(roles);
}

fn get_invalid_queues(state: &mut LuaState) -> LuaResult<u32> {
    let invite_id = String::from_stack(state, 1)?;
    let Some(invite) = find_invite(state, &invite_id)? else {
        return Ok(0);
    };
    let queues = create_table(state);
    for (index, queue) in invite.invalid_queues.iter().enumerate() {
        let item = invalid_queue_to_lua(state, queue);
        set_table_array(state, queues, index as i64 + 1, item);
    }
    state.push(queues);
    Ok(1)
}

fn invalid_queue_to_lua(state: &mut LuaState, queue: &InvalidQueueInfo) -> Val {
    let table = create_table(state);
    set_optional_string_field(state, table, "queueType", queue.queue_type.as_deref());
    set_optional_string_field(state, table, "mapName", queue.map_name.as_deref());
    set_optional_string_field(
        state,
        table,
        "battlefieldType",
        queue.battlefield_type.as_deref(),
    );
    set_optional_i32_field(state, table, "teamSize", queue.team_size);
    set_optional_bool_field(state, table, "isBrawl", queue.is_brawl);
    let lfg_ids = create_table(state);
    for (index, id) in queue.lfg_ids.iter().enumerate() {
        set_table_array(state, lfg_ids, index as i64 + 1, Val::Num(f64::from(*id)));
    }
    table_set(state, table, "lfgIDs", lfg_ids);
    set_optional_i64_field(state, table, "lfgListID", queue.lfg_list_id);
    set_optional_i64_field(state, table, "activityID", queue.activity_id);
    table
}

fn get_referral_info(state: &mut LuaState) -> LuaResult<u32> {
    let invite_id = String::from_stack(state, 1)?;
    let Some(invite) = find_invite(state, &invite_id)? else {
        return Ok(0);
    };
    push_optional_string(state, invite.referral.guid.as_deref());
    push_optional_string(state, invite.referral.name.as_deref());
    push_optional_i32(state, invite.referral.relationship);
    state.push(Val::Bool(invite.referral.is_quick_join));
    push_optional_i64(state, invite.referral.club_id);
    Ok(5)
}

fn respond_to_invite_confirmation(state: &mut LuaState) -> LuaResult<u32> {
    let invite_id = String::from_stack(state, 1)?;
    let _accepted = bool::from_stack(state, 2)?;
    let has_pending_invites = remove_responded_invite(state, &invite_id)?;
    // INFERRED (R88cf): request remaining confirmations after this dialog hides.
    if has_pending_invites {
        crate::lua_api::timer_layout::defer_rust_event(
            state,
            dispatch_pending_confirmation_event,
            "Pending invite confirmation event",
        )?;
    }
    Ok(0)
}

fn remove_responded_invite(state: &mut LuaState, invite_id: &str) -> LuaResult<bool> {
    let mut sim = borrow_state_mut(state)?;
    sim.party_invite_confirmations
        .invites
        .retain(|invite| invite.id != invite_id);
    Ok(!sim.party_invite_confirmations.invites.is_empty())
}

fn dispatch_pending_confirmation_event(state: &mut LuaState) -> LuaResult<u32> {
    if borrow_state(state)?
        .party_invite_confirmations
        .invites
        .is_empty()
    {
        return Ok(0);
    }
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        "GROUP_INVITE_CONFIRMATION",
        &[],
    )?;
    Ok(0)
}

fn find_invite(state: &LuaState, invite_id: &str) -> LuaResult<Option<PendingInviteConfirmation>> {
    Ok(borrow_state(state)?
        .party_invite_confirmations
        .invites
        .iter()
        .find(|invite| invite.id == invite_id)
        .cloned())
}

pub(super) fn push_string(state: &mut LuaState, value: &str) {
    let value = create_string(state, value);
    state.push(value);
}

pub(super) fn push_optional_string(state: &mut LuaState, value: Option<&str>) {
    if let Some(value) = value {
        push_string(state, value);
    } else {
        state.push(Val::Nil);
    }
}

fn push_optional_i32(state: &mut LuaState, value: Option<i32>) {
    state.push(value.map_or(Val::Nil, |value| Val::Num(f64::from(value))));
}

fn push_optional_i64(state: &mut LuaState, value: Option<i64>) {
    state.push(value.map_or(Val::Nil, |value| Val::Num(value as f64)));
}

fn push_optional_f64(state: &mut LuaState, value: Option<f64>) {
    state.push(value.map_or(Val::Nil, Val::Num));
}

fn set_optional_string_field(state: &mut LuaState, table: Val, name: &str, value: Option<&str>) {
    if let Some(value) = value {
        let value = create_string(state, value);
        table_set(state, table, name, value);
    }
}

fn set_optional_i32_field(state: &mut LuaState, table: Val, name: &str, value: Option<i32>) {
    if let Some(value) = value {
        table_set(state, table, name, Val::Num(f64::from(value)));
    }
}

fn set_optional_i64_field(state: &mut LuaState, table: Val, name: &str, value: Option<i64>) {
    if let Some(value) = value {
        table_set(state, table, name, Val::Num(value as f64));
    }
}

fn set_optional_bool_field(state: &mut LuaState, table: Val, name: &str, value: Option<bool>) {
    if let Some(value) = value {
        table_set(state, table, name, Val::Bool(value));
    }
}
