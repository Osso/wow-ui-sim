//! Supplied challenge lifecycle and catalogue. Pinned declarations:
//! docs/specs/challenge-mode-run.md. No native dungeon policy is inferred.
pub(crate) use sim_base::c_api::challenge_run::ActiveKeystone;
pub(crate) use sim_base::c_api::challenge_run::ActiveRun;
pub(crate) use sim_base::c_api::challenge_run::MapInfo;
mod inputs;
#[cfg(feature = "client-mists")]
pub(crate) mod medals;
#[cfg(feature = "client-mists")]
pub mod records;
pub mod scenario;
pub mod timers;

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, create_table};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

fn supports_run() -> bool {
    ACTIVE != ClientProfile::Wrath
}

fn supports_keystone() -> bool {
    matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    )
}

pub fn register(state: &mut LuaState) -> LuaResult<()> {
    if !supports_run() {
        return Ok(());
    }
    let ns = super::ensure_namespace(state, "C_ChallengeMode")?;
    table_set_rust_fn_static(state, ns, "GetActiveChallengeMapID", active_map)?;
    table_set_rust_fn_static(state, ns, "IsChallengeModeActive", is_active)?;
    register_reset(state, ns)?;
    #[cfg(classic_client_api)]
    table_set_rust_fn_static(state, ns, "IsChallengeModeEnabled", is_enabled)?;
    if supports_keystone() {
        table_set_rust_fn_static(state, ns, "GetActiveKeystoneInfo", active_keystone)?;
        table_set_rust_fn_static(state, ns, "GetDeathCount", death_count)?;
        super::c_challenge_mode::register(state)?;
    }
    scenario::register(state)
}

/// The third tab of the Mists group finder (`Blizzard_GroupFinder/Classic/PVEFrame.lua:12`).
/// INFERRED: only Mists has challenge mode dungeons.
#[cfg(classic_client_api)]
fn is_enabled(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(ACTIVE == ClientProfile::Mists));
    Ok(1)
}

#[cfg(modern_retail_api)]
pub(super) use inputs::activate_run;

pub(crate) fn register_maps(
    state: &mut LuaState,
    ns: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(state, ns, "GetMapTable", map_table)?;
    register_map_ui_info(state, ns)
}

pub(crate) fn register_map_ui_info(
    state: &mut LuaState,
    ns: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(state, ns, "GetMapUIInfo", map_info)
}

pub fn register_admin(b: TableBuilder) -> LuaResult<TableBuilder> {
    if !supports_run() {
        return Ok(b);
    }
    let b = b
        .set_function("SetChallengeModeMapInfo", inputs::set_map)?
        .set_function("StartChallengeRun", inputs::start_run)?
        .set_function("ClearChallengeRun", inputs::clear_run)?
        .set_function("CompleteChallengeRun", inputs::complete_run)?
        .set_function("SetScenarioCriteria", scenario::set_criteria)?
        .set_function("SetScenarioCriteriaShown", scenario::set_criteria_shown)?
        .set_function("StartWorldElapsedTimer", timers::start)?
        .set_function("SetWorldElapsedTime", timers::set)?
        .set_function("AdvanceWorldElapsedTime", timers::advance)?
        .set_function("SetChallengeModeResettable", set_resettable)?;
    #[cfg(feature = "client-mists")]
    let b = records::register_admin(b)?;
    if !supports_keystone() {
        return Ok(b);
    }
    b.set_function("ResetActiveKeystoneInfo", inputs::reset_active_keystone)
}

fn active_map(state: &mut LuaState) -> LuaResult<u32> {
    let id = borrow_state(state)?
        .challenge_run
        .active
        .as_ref()
        .map(|run| run.map_id);
    state.push(id.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(1)
}

pub fn is_active(state: &mut LuaState) -> LuaResult<u32> {
    let active = borrow_state(state)?.challenge_run.active.is_some();
    state.push(Val::Bool(active));
    Ok(1)
}

/// The client getter has no "is a run active" test: it publishes the keystone
/// globals verbatim and never returns nothing. A fresh session holds level 0, an
/// empty affix list and `false`. The affix list fills four slots and stops at
/// the first zero slot. See docs/specs/challenge-mode-run.md, keystone globals.
fn active_keystone(state: &mut LuaState) -> LuaResult<u32> {
    let keystone = borrow_state(state)?.challenge_run.active_keystone.clone();
    state.push(Val::Num(f64::from(keystone.level)));
    let affixes = create_table(state);
    state.push(affixes);
    for (index, id) in keystone
        .affixes
        .iter()
        .take_while(|id| **id != 0)
        .enumerate()
    {
        super::helpers::set_table_array(state, affixes, index as i64 + 1, Val::Num(f64::from(*id)));
    }
    state.push(Val::Bool(keystone.charged));
    Ok(3)
}

fn death_count(state: &mut LuaState) -> LuaResult<u32> {
    let run = borrow_state(state)?.challenge_run.active.clone();
    let Some(run) = run else { return Ok(0) };
    state.push(Val::Num(f64::from(run.deaths)));
    state.push(Val::Num(run.time_lost));
    Ok(2)
}

fn map_table(state: &mut LuaState) -> LuaResult<u32> {
    let ids: Vec<_> = borrow_state(state)?
        .challenge_run
        .maps
        .keys()
        .copied()
        .collect();
    let result = create_table(state);
    state.push(result);
    for (index, id) in ids.iter().enumerate() {
        super::helpers::set_table_array(state, result, index as i64 + 1, Val::Num(f64::from(*id)));
    }
    Ok(1)
}

fn map_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let map = borrow_state(state)?.challenge_run.maps.get(&id).cloned();
    let Some(map) = map else { return Ok(0) };
    let name = create_string(state, &map.name);
    state.push(name);
    for value in [
        Some(f64::from(map.id)),
        Some(map.time_limit),
        map.texture,
        Some(map.background),
        Some(f64::from(map.map_id)),
    ] {
        state.push(value.map_or(Val::Nil, Val::Num));
    }
    Ok(6)
}

fn register_reset(
    state: &mut LuaState,
    ns: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(state, ns, "IsChallengeModeResettable", is_resettable)?;
    table_set_rust_fn_static(state, ns, "Reset", reset)
}
fn set_resettable(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.challenge_run.resettable = bool::from_stack(state, 1)?;
    Ok(0)
}
fn is_resettable(state: &mut LuaState) -> LuaResult<u32> {
    let allowed = borrow_state(state)?.challenge_run.resettable;
    state.push(Val::Bool(allowed));
    Ok(1)
}
fn reset(state: &mut LuaState) -> LuaResult<u32> {
    if borrow_state(state)?.challenge_run.resettable {
        inputs::clear_run(state)?;
    }
    Ok(0)
}
