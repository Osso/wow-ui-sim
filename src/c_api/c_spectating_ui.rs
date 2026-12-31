//! The spectated player and the calls that follow it (clean-room 548, `docs/specs/spectating-ui.md`).

use super::helpers::register_methods;
use super::number_argument::{passed_arguments, truncated_integer};
use crate::client_profile::ACTIVE;
use crate::lua_api::globals::real::stdlib_arguments::{coerce_number, usage_error};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set,
};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::HashMap;

/// The game rule that allows spectating: its id and its name in `Enum.GameRule`.
const SPECTATING_RULE: (i32, &str) = (49, "AfterDeathSpectatingUI");

/// What the server told about the spectated player. `SimState::spectating` says whether there is one.
#[derive(Debug, Default)]
pub struct SpectateState {
    pub target_name: String,
    pub item_ids: Vec<u32>,
    /// Quality of the spell item in each inventory slot.
    pub item_qualities: HashMap<i32, u8>,
    /// The requests for another player: `true` for the next one.
    pub change_requests: Vec<bool>,
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if !ACTIVE.shares_retail_12_api() {
        return Ok(());
    }
    register_methods(
        state,
        "C_SpectatingUI",
        &[
            ("IsSpectating", is_spectating),
            ("GetSpectateTargetInfo", target_info),
            ("GetSpectatingPlayerSpellItemQuality", spell_item_quality),
            ("LeaveSpectateMode", leave_spectate_mode),
            ("SpectateChange", spectate_change),
            ("StartSpectating", start_spectating),
        ],
    )
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetSpectateTarget", supply_target)?
        .set_function("SetSpectateItemQuality", supply_item_quality)
}

/// `A_Admin.SetSpectateTarget(name, itemID, ...)`
fn supply_target(state: &mut LuaState) -> LuaResult<u32> {
    let target_name = String::from_stack(state, 1)?;
    let item_ids = (2..=passed_arguments(state))
        .map(|index| u32::from_stack(state, index))
        .collect::<LuaResult<Vec<_>>>()?;
    {
        let mut sim = borrow_state_mut(state)?;
        sim.spectating = true;
        sim.spectate.target_name = target_name;
        sim.spectate.item_ids = item_ids;
    }
    dispatch_event_now(state, "SPECTATE_TARGET_INFO_UPDATED", &[])?;
    Ok(0)
}

fn supply_item_quality(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    let quality = u32::from_stack(state, 2)? as u8;
    borrow_state_mut(state)?
        .spectate
        .item_qualities
        .insert(slot, quality);
    Ok(0)
}

fn is_spectating(state: &mut LuaState) -> LuaResult<u32> {
    let spectating = borrow_state(state)?.spectating;
    state.push(Val::Bool(spectating));
    Ok(1)
}

/// Without a player the table has an empty name and an empty list (INFERRED).
fn target_info(state: &mut LuaState) -> LuaResult<u32> {
    let (name, item_ids) = {
        let sim = borrow_state(state)?;
        (
            sim.spectate.target_name.clone(),
            sim.spectate.item_ids.clone(),
        )
    };
    let info = create_table(state);
    state.push(info);
    let name = create_string(state, &name);
    table_set(state, info, "targetName", name);
    let items = create_table(state);
    table_set(state, info, "itemIds", items);
    for (index, item) in item_ids.into_iter().enumerate() {
        super::helpers::set_table_array(state, items, index as i64 + 1, Val::Num(item.into()));
    }
    Ok(1)
}

fn spell_item_quality(state: &mut LuaState) -> LuaResult<u32> {
    let Some(slot) = coerce_number(state, stack_val(state, 1)) else {
        let usage = "Usage: local quality = C_SpectatingUI.GetSpectatingPlayerSpellItemQuality(inventorySlot)";
        return Err(usage_error(state, 1, usage));
    };
    let slot = truncated_integer(slot)?;
    let quality = {
        let sim = borrow_state(state)?;
        if !sim.spectating {
            return Ok(0);
        }
        sim.spectate.item_qualities.get(&slot).copied().unwrap_or(0)
    };
    state.push(Val::Num(quality.into()));
    Ok(1)
}

/// The end is announced even when no player was spectated (VERIFIED).
fn leave_spectate_mode(state: &mut LuaState) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        sim.spectating = false;
        sim.spectate.target_name.clear();
        sim.spectate.item_ids.clear();
        sim.spectate.item_qualities.clear();
    }
    dispatch_event_now(state, "SPECTATE_END", &[])?;
    Ok(0)
}

/// Only asks the server; the player changes with its answer (VERIFIED).
fn spectate_change(state: &mut LuaState) -> LuaResult<u32> {
    if passed_arguments(state) == 0 {
        return Err(usage_error(
            state,
            1,
            "Usage: C_SpectatingUI.SpectateChange(nextTarget)",
        ));
    }
    let next = !matches!(stack_val(state, 1), Val::Nil | Val::Bool(false));
    borrow_state_mut(state)?.spectate.change_requests.push(next);
    Ok(0)
}

fn start_spectating(state: &mut LuaState) -> LuaResult<u32> {
    let starts = {
        let sim = borrow_state(state)?;
        let (rule_id, rule_name) = SPECTATING_RULE;
        sim.spectating && sim.game_rules.fixed_rule_value(rule_id, rule_name) != 0
    };
    if starts {
        dispatch_event_now(state, "SPECTATE_BEGIN", &[])?;
    }
    Ok(0)
}
