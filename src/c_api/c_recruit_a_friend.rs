//! Supplied RAF version catalog and shared summon cooldown input (seconds).
//! Empty catalogs, zero timing and disabled timers are simulator defaults, not native parity.

use super::helpers::set_table_array;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set,
};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val, runtime_error};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, Default)]
pub struct SummonFriendCooldown {
    pub start_time_seconds: f64,
    pub duration_seconds: f64,
    pub enable_cooldown_timer: bool,
}

/// Supplied no-reward RAF version. Ordering and numeric values are caller inputs.
#[derive(Debug, Clone)]
pub struct RafVersionInfo {
    pub raf_version: i32,
    pub lifetime_months: i32,
    pub spent_months: i32,
    pub available_months: i32,
    pub num_recruits: i32,
    pub num_affordable_rewards: i32,
}

#[derive(Debug, Default)]
pub(crate) struct RafService {
    activities: BTreeMap<(String, u32), RafActivity>,
    activity_claim_request: Option<(String, u32)>,
    link_generation_allowed: bool,
    link_generation_pending: bool,
    reward_claim_pending: Option<i32>,
}

#[derive(Debug)]
struct RafActivity {
    requirements: Vec<String>,
    claimable: bool,
}

fn has_activity_service() -> bool {
    matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever)
}

pub(crate) fn register_activity_service(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    if !has_activity_service() {
        return Ok(());
    }
    table_set_rust_fn_static(
        state,
        ns,
        "GetRecruitActivityRequirementsText",
        activity_requirements,
    )?;
    table_set_rust_fn_static(state, ns, "ClaimActivityReward", claim_activity_reward)?;
    table_set_rust_fn_static(
        state,
        ns,
        "GenerateRecruitmentLink",
        request_recruitment_link,
    )?;
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    table_set_rust_fn_static(state, ns, "RemoveRAFRecruit", remove_recruit_account)?;
    register_legacy_requests(state, ns)
}

// Retail and Forever RecruitAFriendDocumentation.lua:168. INFERRED local removal only.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn remove_recruit_account(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    let removed = borrow_state_mut(state)?.raf_recruit_accounts.remove(&guid);
    state.push(Val::Bool(removed));
    Ok(1)
}

// Retail and Forever RecruitAFriendDocumentation.lua:45,184.
fn register_legacy_requests(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, ns, "ClaimNextReward", claim_next_reward)?;
    table_set_rust_fn_static(
        state,
        ns,
        "RequestUpdatedRecruitmentInfo",
        request_recruitment_refresh,
    )
}

fn claim_next_reward(state: &mut LuaState) -> LuaResult<u32> {
    let version = Option::<i32>::from_stack(state, 1)?;
    let accepted = {
        let mut sim = borrow_state_mut(state)?;
        queue_reward_claim(&mut sim, version)
    };
    state.push(Val::Bool(accepted));
    Ok(1)
}

fn queue_reward_claim(sim: &mut crate::lua_api::state::SimState, version: Option<i32>) -> bool {
    if !sim.raf_system_enabled || sim.raf_service.reward_claim_pending.is_some() {
        return false;
    }
    // R88h202: the omitted version selects version 3, not the last row.
    const DEFAULT_REWARD_VERSION: i32 = 3;
    let id = version.unwrap_or(DEFAULT_REWARD_VERSION);
    let row = sim.raf_versions.iter().find(|row| row.raf_version == id);
    let Some(row) = row.filter(|row| row.num_affordable_rewards > 0) else {
        return false;
    };
    sim.raf_service.reward_claim_pending = Some(row.raf_version);
    true
}

fn request_recruitment_refresh(state: &mut LuaState) -> LuaResult<u32> {
    let accepted = {
        let mut sim = borrow_state_mut(state)?;
        // The supplied link eligibility is our recruiting-state input.
        let recruiting = sim.raf_system_enabled && sim.raf_service.link_generation_allowed;
        let accepted = recruiting && !sim.raf_recruitment_refresh_pending;
        sim.raf_recruitment_refresh_pending |= accepted;
        accepted
    };
    state.push(Val::Bool(accepted));
    Ok(1)
}

pub(crate) fn register_activity_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    if !has_activity_service() {
        return Ok(builder);
    }
    builder
        .set_function("SetRafActivity", supply_activity)?
        .set_function("SetRafLinkGenerationAllowed", supply_link_generation)
}

fn activity_key(state: &LuaState, activity: i32, acceptance: i32) -> LuaResult<(String, u32)> {
    Ok((
        String::from_stack(state, acceptance)?,
        u32::from_stack(state, activity)?,
    ))
}

fn supply_activity(state: &mut LuaState) -> LuaResult<u32> {
    let key = activity_key(state, 2, 1)?;
    let json = String::from_stack(state, 3)?;
    let requirements = serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("invalid activity requirements: {error}")))?;
    let claimable = bool::from_stack(state, 4)?;
    let activity = RafActivity {
        requirements,
        claimable,
    };
    borrow_state_mut(state)?
        .raf_service
        .activities
        .insert(key, activity);
    Ok(0)
}

fn activity_requirements(state: &mut LuaState) -> LuaResult<u32> {
    let key = activity_key(state, 1, 2)?;
    let requirements = borrow_state(state)?
        .raf_service
        .activities
        .get(&key)
        .map(|activity| activity.requirements.clone())
        .unwrap_or_default();
    let result = create_table(state);
    for (index, requirement) in requirements.iter().enumerate() {
        let text = create_string(state, requirement);
        set_table_array(state, result, index as i64 + 1, text);
    }
    state.push(result);
    Ok(1)
}

fn claim_activity_reward(state: &mut LuaState) -> LuaResult<u32> {
    let key = activity_key(state, 1, 2)?;
    let accepted = {
        let service = &mut borrow_state_mut(state)?.raf_service;
        let eligible = service
            .activities
            .get(&key)
            .is_some_and(|activity| activity.claimable);
        if eligible {
            service.activity_claim_request = Some(key);
        }
        eligible
    };
    state.push(Val::Bool(accepted));
    Ok(1)
}

fn supply_link_generation(state: &mut LuaState) -> LuaResult<u32> {
    let allowed = bool::from_stack(state, 1)?;
    let service = &mut borrow_state_mut(state)?.raf_service;
    service.link_generation_allowed = allowed;
    service.link_generation_pending = false;
    Ok(0)
}

fn request_recruitment_link(state: &mut LuaState) -> LuaResult<u32> {
    let accepted = {
        let service = &mut borrow_state_mut(state)?.raf_service;
        let accepted = service.link_generation_allowed && !service.link_generation_pending;
        service.link_generation_pending |= accepted;
        accepted
    };
    state.push(Val::Bool(accepted));
    Ok(1)
}

pub(crate) fn add_version_input(state: &mut LuaState) -> LuaResult<u32> {
    let version = RafVersionInfo {
        raf_version: i32::from_stack(state, 1)?,
        lifetime_months: i32::from_stack(state, 2)?,
        spent_months: i32::from_stack(state, 3)?,
        available_months: i32::from_stack(state, 4)?,
        num_recruits: i32::from_stack(state, 5)?,
        num_affordable_rewards: i32::from_stack(state, 6)?,
    };
    borrow_state_mut(state)?.raf_versions.push(version);
    Ok(0)
}

pub(crate) fn clear_version_inputs(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    sim.raf_versions.clear();
    sim.raf_service.reward_claim_pending = None;
    sim.raf_recruitment_refresh_pending = false;
    Ok(0)
}

pub(crate) fn get_raf_info(state: &mut LuaState) -> LuaResult<u32> {
    let (versions, claim_in_progress) = {
        let sim = borrow_state(state)?;
        (
            sim.raf_versions.clone(),
            sim.raf_service.reward_claim_pending.is_some(),
        )
    };
    let info = create_table(state);
    let rows = create_table(state);
    for (index, version) in versions.iter().enumerate() {
        let row = encode_version(state, version);
        set_table_array(state, rows, index as i64 + 1, row);
    }
    table_set(state, info, "versions", rows);
    table_set(state, info, "recruitmentInfo", Val::Nil);
    let recruits = create_table(state);
    table_set(state, info, "recruits", recruits);
    table_set(state, info, "claimInProgress", Val::Bool(claim_in_progress));
    state.push(info);
    Ok(1)
}

fn encode_version(state: &mut LuaState, version: &RafVersionInfo) -> Val {
    let row = create_table(state);
    for (name, value) in [
        ("rafVersion", version.raf_version),
        ("numRecruits", version.num_recruits),
        ("numAffordableRewards", version.num_affordable_rewards),
    ] {
        table_set(state, row, name, Val::Num(value as f64));
    }
    let months = encode_month_count(state, version);
    table_set(state, row, "monthCount", months);
    let rewards = create_table(state);
    table_set(state, row, "rewards", rewards);
    table_set(state, row, "nextReward", Val::Nil);
    row
}

fn encode_month_count(state: &mut LuaState, version: &RafVersionInfo) -> Val {
    let months = create_table(state);
    for (name, value) in [
        ("lifetimeMonths", version.lifetime_months),
        ("spentMonths", version.spent_months),
        ("availableMonths", version.available_months),
    ] {
        table_set(state, months, name, Val::Num(value as f64));
    }
    months
}

pub(crate) fn get_summon_friend_cooldown(state: &mut LuaState) -> LuaResult<u32> {
    let cooldown = borrow_state(state)?.summon_friend_cooldown;
    state.push(Val::Num(cooldown.start_time_seconds));
    state.push(Val::Num(cooldown.duration_seconds));
    state.push(Val::Bool(cooldown.enable_cooldown_timer));
    Ok(3)
}

// INFERRED: Retail/Forever RecruitAFriendDocumentation.lua:150,159.
#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
pub(crate) fn is_system_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.raf_system_enabled;
    state.push(Val::Bool(enabled));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
pub(crate) fn is_system_supported(state: &mut LuaState) -> LuaResult<u32> {
    let supported = borrow_state(state)?.raf_system_supported;
    state.push(Val::Bool(supported));
    Ok(1)
}

/// Retail RecruitAFriendDocumentation.lua:126; INFERRED supplied relationships.
pub(crate) fn is_recruit_a_friend_linked(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    let linked = borrow_state(state)?.raf_linked_guids.contains(&guid);
    state.push(Val::Bool(linked));
    Ok(1)
}

pub(crate) fn set_linked_guid(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    let linked = bool::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    if linked {
        sim.raf_linked_guids.insert(guid);
    } else {
        sim.raf_linked_guids.remove(&guid);
    }
    Ok(0)
}
