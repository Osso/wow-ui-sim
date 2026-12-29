//! Snapshot publication of the explicit active-brawl input.

use crate::c_api::global_val;
use crate::lua_api::globals::battlefield_verbs::queue_battlefield;
use crate::lua_api::globals::state_backed_queries::dispatch_named_game_error;
use crate::lua_api::methods::{
    borrow_state, create_string, create_table, table_set, table_set_num, val_to_string,
};
use crate::lua_api::state::SimState;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

use super::PvpBrawlInfo;

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        namespace,
        "GetActiveBrawlInfo",
        get_active_brawl_info,
    )?;
    // Retail, PTR and WowForever PvpInfoDocumentation.lua declare
    // GetSpecialEventBrawlInfo (:775), GetAvailableBrawlInfo (:255) and JoinBrawl (:1163).
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        table_set_rust_fn_static(
            state,
            namespace,
            "GetSpecialEventBrawlInfo",
            get_special_event_brawl_info,
        )?;
        table_set_rust_fn_static(
            state,
            namespace,
            "GetAvailableBrawlInfo",
            get_available_brawl_info,
        )?;
        table_set_rust_fn_static(state, namespace, "JoinBrawl", join_brawl)?;
        // PvpInfoDocumentation.lua; stock caller Blizzard_PVPUI.lua (ConquestFrame).
        table_set_rust_fn_static(state, namespace, "JoinRatedBGBlitz", join_rated_bg_blitz)?;
        // Stock callers: the slash commands of SlashCommandsOverrides.lua:246 and :282.
        table_set_rust_fn_static(
            state,
            namespace,
            "StartSoloRBGWarGameByName",
            start_solo_war_game,
        )?;
        table_set_rust_fn_static(
            state,
            namespace,
            "StartSpectatorSoloRBGWarGame",
            start_spectator_war_game,
        )?;
    }
    Ok(())
}

/// VERIFIED (clean-room 508-A): the local result number is 0 after the request and also on refusals.
/// The simulated server has no other player who accepts a war game.
fn start_solo_war_game(state: &mut LuaState) -> LuaResult<u32> {
    String::from_stack(state, 1)?;
    state.push(Val::Num(0.0));
    Ok(1)
}

/// See [`start_solo_war_game`].
fn start_spectator_war_game(state: &mut LuaState) -> LuaResult<u32> {
    f64::from_stack(state, 1)?;
    f64::from_stack(state, 2)?;
    String::from_stack(state, 3)?;
    bool::from_stack(state, 4)?;
    state.push(Val::Num(0.0));
    Ok(1)
}

fn get_active_brawl_info(state: &mut LuaState) -> LuaResult<u32> {
    let record = borrow_state(state)?.active_brawl.clone();
    push_brawl_info(state, record)
}

fn get_special_event_brawl_info(state: &mut LuaState) -> LuaResult<u32> {
    let record = borrow_state(state)?.special_event_brawl.clone();
    push_brawl_info(state, record.map(Into::into))
}

fn get_available_brawl_info(state: &mut LuaState) -> LuaResult<u32> {
    let record = unexpired_available_brawl(&*borrow_state(state)?)?;
    push_brawl_info(state, record)
}

/// The supplied available brawl with its time left; none after its deadline.
fn unexpired_available_brawl(sim: &SimState) -> LuaResult<Option<PvpBrawlInfo>> {
    let Some(cache) = &sim.available_brawl else {
        return Ok(None);
    };
    if cache.record.brawl_id == 0 {
        return Ok(None);
    }
    let deadline = cache
        .received_at
        .checked_add(cache.duration.unwrap_or_default())
        .ok_or_else(|| rilua::runtime_error("available brawl deadline overflow"))?;
    let now = sim.clock_elapsed();
    if now > deadline {
        return Ok(None);
    }
    let mut record = cache.record.clone();
    record.time_left_until_next_change = Some((deadline - now).as_secs_f64());
    Ok(Some(record))
}

/// `C_PvP.JoinBrawl(isSpecialBrawl = false)` (`PvpInfoDocumentation.lua:1163`).
/// INFERRED: queues for the supplied brawl; without one that can queue, nothing happens.
fn join_brawl(state: &mut LuaState) -> LuaResult<u32> {
    let is_special = bool::from_stack(state, 1)?;
    if !has_queue_role(state)? {
        return Ok(0);
    }
    let record = {
        let sim = borrow_state(state)?;
        if is_special {
            sim.special_event_brawl.clone().map(Into::into)
        } else {
            unexpired_available_brawl(&sim)?
        }
    };
    if let Some(record) = record.filter(|record: &PvpBrawlInfo| record.can_queue) {
        queue_battlefield(state, record.name)?;
    }
    Ok(0)
}

/// INFERRED: the queue has the name of the Battleground Blitz bracket in the stock window.
fn join_rated_bg_blitz(state: &mut LuaState) -> LuaResult<u32> {
    if !has_queue_role(state)? {
        return Ok(0);
    }
    let bracket = global_val(state, "PVP_RATED_BG_BLITZ");
    let name = val_to_string(state, bracket).unwrap_or_default();
    queue_battlefield(state, name)?;
    Ok(0)
}

/// VERIFIED (clean-room 508-A): without a role both functions report the error and send no request.
fn has_queue_role(state: &mut LuaState) -> LuaResult<bool> {
    let roles = borrow_state(state)?.lfg_roles.clone();
    let selected = roles.tank || roles.healer || roles.dps;
    if !selected {
        dispatch_named_game_error(
            state,
            "LE_GAME_ERR_LFG_NO_ROLES_SELECTED",
            "ERR_LFG_NO_ROLES_SELECTED",
        )?;
    }
    Ok(selected)
}

fn push_brawl_info(state: &mut LuaState, record: Option<PvpBrawlInfo>) -> LuaResult<u32> {
    let result = match record {
        Some(record) => build_brawl_table(state, &record),
        None => Val::Nil,
    };
    state.push(result);
    Ok(1)
}

fn build_brawl_table(state: &mut LuaState, record: &PvpBrawlInfo) -> Val {
    let table = create_table(state);
    for (key, value) in [
        ("brawlID", record.brawl_id as f64),
        ("minLevel", record.min_level as f64),
        ("maxLevel", record.max_level as f64),
        ("brawlType", record.brawl_type as f64),
        ("minItemLevel", record.min_item_level),
    ] {
        table_set(state, table, key, Val::Num(value));
    }
    for (key, value) in [
        ("name", record.name.as_str()),
        ("shortDescription", record.short_description.as_str()),
        ("longDescription", record.long_description.as_str()),
    ] {
        let value = create_string(state, value);
        table_set(state, table, key, value);
    }
    for (key, value) in [
        ("canQueue", record.can_queue),
        ("groupsAllowed", record.groups_allowed),
        ("crossFactionAllowed", record.cross_faction_allowed),
        ("includesAllArenas", record.includes_all_arenas),
        ("shouldHideRewardIcon", record.should_hide_reward_icon),
    ] {
        table_set(state, table, key, Val::Bool(value));
    }
    if let Some(time) = record.time_left_until_next_change {
        table_set(state, table, "timeLeftUntilNextChange", Val::Num(time));
    }
    let maps = build_map_names(state, &record.map_names);
    table_set(state, table, "mapNames", maps);
    table
}

fn build_map_names(state: &mut LuaState, names: &[String]) -> Val {
    let array = create_table(state);
    let Val::Table(table) = array else {
        unreachable!()
    };
    for (index, name) in names.iter().enumerate() {
        let value = create_string(state, name);
        table_set_num(state, table, (index + 1) as f64, value);
    }
    array
}
