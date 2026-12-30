//! Applicant snapshots for the player's premade listing. Read and refresh contracts: R88h158.
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::lfg_list::catalog::u32_array_table;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set,
};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::closure::RustFn;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use serde::Deserialize;
use std::collections::{BTreeMap, HashSet};

use super::c_lfg_list_search::{DungeonScore, PvpRating, set_dungeon_score, set_pvp_rating};

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct Applicant {
    #[serde(rename = "applicantID")]
    pub applicant_id: u32,
    pub application_status: String,
    pub pending_application_status: Option<String>,
    pub is_new: bool,
    pub comment: String,
    #[serde(rename = "displayOrderID")]
    pub display_order_id: u32,
    pub members: Vec<ApplicantMember>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct ApplicantMember {
    pub name: Option<String>,
    pub class: Option<String>,
    pub localized_class: Option<String>,
    pub level: u32,
    pub item_level: f64,
    pub honor_level: u32,
    pub tank: bool,
    pub healer: bool,
    pub damage: bool,
    pub assigned_role: String,
    pub relationship: Option<String>,
    pub dungeon_score: f64,
    pub pvp_item_level: f64,
    pub faction_group: Option<u32>,
    #[serde(rename = "raceID")]
    pub race_id: u32,
    #[serde(rename = "specID")]
    pub spec_id: u32,
    pub is_leaver: bool,
    pub stats: BTreeMap<u32, f64>,
    pub best_dungeon_score: Option<DungeonScore>,
    pub dungeon_scores: BTreeMap<u32, DungeonScore>,
    pub pvp_ratings: BTreeMap<u32, PvpRating>,
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if ACTIVE == ClientProfile::Wrath {
        return Ok(());
    }
    let ns = super::ensure_namespace(state, "C_LFGList")?;
    for (name, method) in [
        ("GetApplicantInfo", applicant_info as RustFn),
        (
            "GetApplicantDungeonScoreForListing",
            dungeon_score_for_listing,
        ),
        (
            "GetApplicantPvpRatingInfoForListing",
            pvp_rating_for_listing,
        ),
    ] {
        table_set_rust_fn_static(state, ns, name, method)?;
    }
    if ACTIVE.shares_retail_12_api() {
        table_set_rust_fn_static(
            state,
            ns,
            "GetApplicantBestDungeonScore",
            best_dungeon_score,
        )?;
    }
    if cfg!(group_finder_api) {
        register_viewer(state, ns)?;
    }
    Ok(())
}

fn register_viewer(
    state: &mut LuaState,
    ns: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    for (name, method) in [
        ("GetApplicants", applicants as RustFn),
        ("GetApplicantMemberInfo", member_info),
        ("GetApplicantMemberStats", member_stats),
        ("GetNumInvitedApplicantMembers", invited_count),
        ("GetNumPendingApplicantMembers", pending_count),
        ("InviteApplicant", invite),
        ("DeclineApplicant", decline),
        ("RemoveApplicant", remove),
        ("RefreshApplicants", refresh),
        ("SetApplicantMemberRole", set_member_role),
    ] {
        table_set_rust_fn_static(state, ns, name, method)?;
    }
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    if ACTIVE != ClientProfile::Wrath {
        builder.set_function("SetLfgApplicants", supply_applicants)
    } else {
        Ok(builder)
    }
}

fn supply_applicants(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let applicants: Vec<Applicant> = serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("SetLfgApplicants: {error}")))?;
    let mut seen = HashSet::new();
    if applicants
        .iter()
        .any(|row| row.applicant_id == 0 || !seen.insert(row.applicant_id))
    {
        return Err(runtime_error(
            "SetLfgApplicants: applicant IDs must be positive and unique",
        ));
    }
    let is_new = applicants.iter().any(|row| row.is_new);
    {
        let mut sim = borrow_state_mut(state)?;
        sim.lfg_applicants = applicants;
        update_counts(&mut sim);
    }
    notify_list(state, is_new)?;
    Ok(0)
}

pub(crate) fn applicant_counts(rows: &[Applicant], include_hidden: bool) -> (i32, i32) {
    let visible = rows
        .iter()
        .filter(|row| include_hidden || row.display_order_id != 0);
    let total = visible.clone().count() as i32;
    let active = visible
        .filter(|row| row.application_status == "applied")
        .count() as i32;
    (total, active)
}

pub(crate) fn update_counts(sim: &mut crate::lua_api::SimState) {
    let (total, active) = applicant_counts(&sim.lfg_applicants, false);
    sim.lfg_list_counts.applicants_total = total;
    sim.lfg_list_counts.applicants_viewed = active;
}

pub(crate) fn include_hidden(state: &LuaState) -> bool {
    !matches!(stack_val(state, 1), Val::Nil | Val::Bool(false))
}

fn has_manager(sim: &crate::lua_api::SimState) -> bool {
    sim.lfg_active_entry.is_some() || !sim.lfg_applicants.is_empty()
}

fn notify_list(state: &mut LuaState, new_entry: bool) -> LuaResult<()> {
    dispatch_event_now(
        state,
        "LFG_LIST_APPLICANT_LIST_UPDATED",
        &[Val::Bool(new_entry), Val::Bool(new_entry)],
    )
}

fn notify_applicant(state: &mut LuaState, id: u32) -> LuaResult<()> {
    dispatch_event_now(state, "LFG_LIST_APPLICANT_UPDATED", &[Val::Num(id.into())])
}

fn applicants(state: &mut LuaState) -> LuaResult<u32> {
    let include_hidden = include_hidden(state);
    let ids: Vec<_> = {
        let sim = borrow_state(state)?;
        if !has_manager(&sim) {
            return Ok(0);
        }
        sim.lfg_applicants
            .iter()
            .filter(|row| include_hidden || row.display_order_id != 0)
            .map(|row| row.applicant_id)
            .collect()
    };
    let table = u32_array_table(state, &ids);
    state.push(table);
    Ok(1)
}

fn applicant_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let row = borrow_state(state)?
        .lfg_applicants
        .iter()
        .find(|row| row.applicant_id == id)
        .cloned();
    let Some(row) = row else {
        return Ok(0);
    };
    let table = create_table(state);
    table_set(state, table, "applicantID", Val::Num(id.into()));
    table_set(
        state,
        table,
        "numMembers",
        Val::Num(row.members.len() as f64),
    );
    table_set(
        state,
        table,
        "displayOrderID",
        Val::Num(row.display_order_id.into()),
    );
    table_set(state, table, "isNew", Val::Bool(row.is_new));
    publish_applicant_text(state, table, &row);
    state.push(table);
    Ok(1)
}

fn publish_applicant_text(state: &mut LuaState, table: Val, row: &Applicant) {
    for (key, value) in [
        ("applicationStatus", Some(row.application_status.as_str())),
        (
            "pendingApplicationStatus",
            row.pending_application_status.as_deref(),
        ),
        ("comment", Some(row.comment.as_str())),
    ] {
        if let Some(text) = value {
            let value = create_string(state, text);
            table_set(state, table, key, value);
        }
    }
}

fn read_member(state: &LuaState) -> LuaResult<Option<ApplicantMember>> {
    let id = u32::from_stack(state, 1)?;
    let index = u32::from_stack(state, 2)?;
    let sim = borrow_state(state)?;
    Ok(sim
        .lfg_applicants
        .iter()
        .find(|row| row.applicant_id == id)
        .and_then(|row| row.members.get(index.checked_sub(1)? as usize))
        .cloned())
}

fn push_text(state: &mut LuaState, value: Option<&str>) {
    let value = value.map_or(Val::Nil, |text| create_string(state, text));
    state.push(value);
}

fn push_number(state: &mut LuaState, value: Option<u32>) {
    state.push(value.map_or(Val::Nil, |number| Val::Num(number.into())));
}

fn member_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(member) = read_member(state)? else {
        return Ok(0);
    };
    push_identity(state, &member);
    state.push(Val::Num(member.level.into()));
    state.push(Val::Num(member.item_level));
    state.push(Val::Num(member.honor_level.into()));
    for role in [member.tank, member.healer, member.damage] {
        state.push(Val::Bool(role));
    }
    let role = if member.assigned_role.is_empty() {
        "NONE"
    } else {
        &member.assigned_role
    };
    push_text(state, Some(role));
    push_text(state, member.relationship.as_deref());
    state.push(Val::Num(member.dungeon_score));
    state.push(Val::Num(member.pvp_item_level));
    push_number(state, member.faction_group);
    state.push(Val::Num(member.race_id.into()));
    state.push(Val::Num(member.spec_id.into()));
    state.push(Val::Bool(member.is_leaver));
    Ok(17)
}

fn push_identity(state: &mut LuaState, member: &ApplicantMember) {
    let identity = if member.name.is_some() {
        [
            member.name.as_deref(),
            member.class.as_deref(),
            member.localized_class.as_deref(),
        ]
    } else {
        [None; 3]
    };
    for value in identity {
        push_text(state, value);
    }
}

fn member_stats(state: &mut LuaState) -> LuaResult<u32> {
    let Some(member) = read_member(state)? else {
        return Ok(0);
    };
    let table = create_table(state);
    for (id, value) in member.stats {
        super::helpers::set_table_array(state, table, id as i64, Val::Num(value));
    }
    state.push(table);
    Ok(1)
}

fn push_score(state: &mut LuaState, score: Option<&DungeonScore>) -> LuaResult<u32> {
    let Some(score) = score else {
        return Ok(0);
    };
    let row = create_table(state);
    set_dungeon_score(state, row, score);
    state.push(row);
    Ok(1)
}

fn best_dungeon_score(state: &mut LuaState) -> LuaResult<u32> {
    let member = read_member(state)?;
    push_score(
        state,
        member
            .as_ref()
            .and_then(|row| row.best_dungeon_score.as_ref()),
    )
}

fn dungeon_score_for_listing(state: &mut LuaState) -> LuaResult<u32> {
    let activity = u32::from_stack(state, 3)?;
    let member = read_member(state)?;
    push_score(
        state,
        member
            .as_ref()
            .and_then(|row| row.dungeon_scores.get(&activity)),
    )
}

fn pvp_rating_for_listing(state: &mut LuaState) -> LuaResult<u32> {
    let activity = u32::from_stack(state, 3)?;
    let member = read_member(state)?;
    let Some(rating) = member
        .as_ref()
        .and_then(|row| row.pvp_ratings.get(&activity))
    else {
        return Ok(0);
    };
    let row = create_table(state);
    set_pvp_rating(state, row, rating);
    state.push(row);
    Ok(1)
}

fn count_members(state: &mut LuaState, matches: impl Fn(&Applicant) -> bool) -> LuaResult<u32> {
    let count: usize = borrow_state(state)?
        .lfg_applicants
        .iter()
        .filter(|row| matches(row))
        .map(|row| row.members.len())
        .sum();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn has_invitation(row: &Applicant) -> bool {
    row.application_status == "invited"
        || row.pending_application_status.as_deref() == Some("invited")
}

fn invited_count(state: &mut LuaState) -> LuaResult<u32> {
    count_members(state, has_invitation)
}

// INFERRED: the auto-accept consumer adds pending and invited member counts.
// Waiting applicants without an outstanding invitation are pending candidates.
fn pending_count(state: &mut LuaState) -> LuaResult<u32> {
    count_members(state, |row| {
        row.application_status == "applied"
            && !has_invitation(row)
            && row.pending_application_status.is_none()
    })
}

fn invite(state: &mut LuaState) -> LuaResult<u32> {
    transition(state, "invited")
}
fn decline(state: &mut LuaState) -> LuaResult<u32> {
    transition(state, "declined")
}

fn transition(state: &mut LuaState, target: &str) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    {
        let mut sim = borrow_state_mut(state)?;
        let Some(row) = sim
            .lfg_applicants
            .iter_mut()
            .find(|row| row.applicant_id == id)
        else {
            return Ok(0);
        };
        if row.application_status != "applied" || row.pending_application_status.is_some() {
            return Ok(0);
        }
        // INFERRED: submit a pending transition; the host snapshot acknowledges it.
        row.pending_application_status = Some(target.to_owned());
    }
    notify_applicant(state, id)?;
    Ok(0)
}

fn remove(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    {
        let mut sim = borrow_state_mut(state)?;
        let previous = sim.lfg_applicants.len();
        sim.lfg_applicants
            .retain(|row| row.applicant_id != id || keep_applicant(row));
        if previous == sim.lfg_applicants.len() {
            return Ok(0);
        }
        update_counts(&mut sim);
    }
    notify_list(state, false)?;
    Ok(0)
}

fn keep_applicant(row: &Applicant) -> bool {
    matches!(row.application_status.as_str(), "applied" | "invited")
}

fn refresh(state: &mut LuaState) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        if !has_manager(&sim) {
            return Ok(0);
        }
        sim.lfg_applicants.retain(keep_applicant);
        for row in &mut sim.lfg_applicants {
            row.is_new = false;
        }
        update_counts(&mut sim);
    }
    notify_list(state, false)?;
    Ok(0)
}

fn set_member_role(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let index = u32::from_stack(state, 2)?;
    let role = String::from_stack(state, 3)?;
    {
        let mut sim = borrow_state_mut(state)?;
        let Some(row) = sim
            .lfg_applicants
            .iter_mut()
            .find(|row| row.applicant_id == id && row.application_status == "applied")
        else {
            return Ok(0);
        };
        let Some(index) = index.checked_sub(1) else {
            return Ok(0);
        };
        let Some(member) = row.members.get_mut(index as usize) else {
            return Ok(0);
        };
        if !supports_role(member, &role) || member.assigned_role == role {
            return Ok(0);
        }
        member.assigned_role = role;
    }
    notify_applicant(state, id)?;
    Ok(0)
}

fn supports_role(member: &ApplicantMember, role: &str) -> bool {
    match role {
        "TANK" => member.tank,
        "HEALER" => member.healer,
        "DAMAGER" => member.damage,
        _ => false,
    }
}
