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
    outgoing: Option<OutgoingInvite>,
}

#[derive(Clone, Debug)]
struct OutgoingInvite {
    kind: &'static str,
    name: String,
    guid: Option<String>,
    roles: [Option<bool>; 3],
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
    #[serde(default)]
    roles_invalid: bool,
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
    register_outgoing(state, namespace)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetInviteConfirmationInvalidQueues",
        get_invalid_queues,
    )?;
    table_set_rust_fn_static(state, namespace, "GetInviteReferralInfo", get_referral_info)?;
    table_set_rust_fn_static(
        state,
        state.global,
        "GetNextPendingInviteConfirmation",
        next_pending,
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
    builder
        .set_function("SetPendingInviteConfirmations", set_pending_invites)?
        .set_function("GetOutgoingPartyInvite", get_outgoing)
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
    state.push(Val::Bool(invite.roles_invalid));
    state.push(Val::Bool(invite.will_convert_to_raid));
    push_optional_i32(state, invite.level);
    push_optional_i32(state, invite.spec);
    push_optional_f64(state, invite.item_level);
    state.push(Val::Bool(invite.is_cross_faction));
    push_optional_string(state, invite.player_faction_group.as_deref());
    push_optional_string(state, invite.localized_faction.as_deref());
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

fn push_string(state: &mut LuaState, value: &str) {
    let value = create_string(state, value);
    state.push(value);
}

fn push_optional_string(state: &mut LuaState, value: Option<&str>) {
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

// Retail/Forever PartyInfoDocumentation.lua:69,80,114,519.
// INFERRED: record the server-bound request without inventing membership or settlement.
fn register_outgoing(
    state: &mut LuaState,
    ns: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    for (name, func) in [
        ("ConfirmInviteTravelPass", confirm_travel as rilua::RustFn),
        ("ConfirmInviteUnit", confirm_unit),
        ("ConfirmRequestInviteFromUnit", confirm_request),
        ("RequestInviteFromUnit", request_invite),
    ] {
        table_set_rust_fn_static(state, ns, name, func)?;
    }
    Ok(())
}

fn confirm_travel(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 2)?;
    record_outgoing(state, "travel", Some(guid), [None; 3])
}

fn confirm_unit(state: &mut LuaState) -> LuaResult<u32> {
    record_outgoing(state, "invite", None, [None; 3])
}

fn confirm_request(state: &mut LuaState) -> LuaResult<u32> {
    record_role_request(state, "confirmRequest")
}

fn request_invite(state: &mut LuaState) -> LuaResult<u32> {
    record_role_request(state, "request")
}

fn record_role_request(state: &mut LuaState, kind: &'static str) -> LuaResult<u32> {
    let roles = [
        Option::<bool>::from_stack(state, 2)?,
        Option::<bool>::from_stack(state, 3)?,
        Option::<bool>::from_stack(state, 4)?,
    ];
    record_outgoing(state, kind, None, roles)
}

fn record_outgoing(
    state: &mut LuaState,
    kind: &'static str,
    guid: Option<String>,
    roles: [Option<bool>; 3],
) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    borrow_state_mut(state)?.party_invite_confirmations.outgoing = Some(OutgoingInvite {
        kind,
        name,
        guid,
        roles,
    });
    Ok(0)
}

fn get_outgoing(state: &mut LuaState) -> LuaResult<u32> {
    let Some(request) = borrow_state(state)?
        .party_invite_confirmations
        .outgoing
        .clone()
    else {
        return Ok(0);
    };
    push_string(state, request.kind);
    push_string(state, &request.name);
    push_optional_string(state, request.guid.as_deref());
    for role in request.roles {
        state.push(role.map_or(Val::Nil, Val::Bool));
    }
    Ok(6)
}
