//! WM92 PTR 70668 SpellRangeVisualization inputs and local stores.
//! WM103b closes the same-image state model: three standalone values, the
//! matching Leave comparison, and one builder reader of flag then value.
//! The pinned PTR UI is 70493; this is not same-build native evidence.

pub(crate) mod unknown_policy;

use super::number_argument::{NumberKind, number_or_reason};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use std::collections::HashMap;

/// A supplied action record and its optional successful visualization lookup.
#[derive(Clone, Debug, PartialEq)]
pub struct ActionVisualizationRecord {
    pub identity: String,
    pub visualization_value: Option<u32>,
}

/// Empty inputs mean unavailable records/installed object, not native defaults.
/// Events, tooltip ownership, combat and taint policy remain UNKNOWN; no extra
/// effects are modeled beyond the recovered local stores.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SpellRangeVisualizationState {
    pub installed_object_identity: Option<String>,
    pub records: HashMap<u32, ActionVisualizationRecord>,
    /// Native converted slot, zero-based. Leave preserves it.
    pub stored_slot: Option<u32>,
    pub value: u32,
    pub enabled: bool,
}

impl SpellRangeVisualizationState {
    /// VERIFIED WM103b: the reader used by the range-visualization builder.
    /// It tests the flag first, then rejects a zero value even when the flag
    /// is set, and never reads the stored slot.
    ///
    /// UNKNOWN - builder gameplay effect: whether the resolved record changes
    /// the cursor, reticle, action button or tooltip is outside WM103b's
    /// windows. Nothing consumes this override yet; this method is the named
    /// seam to the future range-visualization model.
    pub fn range_visualization_override(&self) -> Option<u32> {
        if !self.enabled || self.value == 0 {
            return None;
        }
        Some(self.value)
    }
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if ACTIVE != ClientProfile::Ptr {
        return Ok(());
    }
    // Pinned PTR ActionBarFrameDocumentation.lua:35–44,960–969.
    let namespace = super::helpers::ensure_namespace(state, "C_ActionBar")?;
    table_set_rust_fn_static(state, namespace, "EnterActionButton", enter)?;
    table_set_rust_fn_static(state, namespace, "LeaveActionButton", leave)?;
    Ok(())
}

pub(crate) fn argument_error(index: i32, function: &str, reason: &str) -> rilua::LuaError {
    rilua::runtime_error(format!("bad argument #{index} to '{function}' ({reason})"))
}

/// Subtract before truncation: 0 is unusable, but 0.25 selects converted slot 0.
fn read_slot(state: &LuaState, function: &str) -> LuaResult<Option<u32>> {
    let usage = format!("Usage: C_ActionBar.{function}(actionID)");
    let converted = read_converted_slot(state, function, &usage)?;
    Ok(super::action_slot::slot_index(converted))
}

pub(crate) fn read_converted_slot(state: &LuaState, function: &str, usage: &str) -> LuaResult<i32> {
    let number = number_or_reason(state, 1, NumberKind::Uint32, usage)
        .map_err(|reason| argument_error(1, function, &reason))?;
    Ok(unknown_policy::narrow_converted_slot(
        (number - 1.0).trunc(),
    ))
}

fn select_visualization(
    sim: &crate::lua_api::SimState,
    slot: u32,
    rule_key: &sim_game_rules::GameRuleKey,
) -> Option<u32> {
    if !sim.game_rules.rule_is_active(rule_key) {
        return None;
    }
    // INFERRED: as each other reader of a slot, that of the replacing spell.
    let spell = crate::c_api::spell_overrides::slot_spell(sim, slot + 1)?;
    let inputs = &sim.spell_range_visualization;
    let record = inputs.records.get(&spell)?;
    let installed_identity = inputs.installed_object_identity.as_ref()?;
    if installed_identity == &record.identity {
        return None;
    }
    record.visualization_value
}

fn enter(state: &mut LuaState) -> LuaResult<u32> {
    let Some(slot) = read_slot(state, "EnterActionButton")? else {
        return Ok(0);
    };
    let rule_key =
        super::c_game_rules::key_from_name(state, "ActionCombatSpellHitIndicationEnabled");
    let mut sim = borrow_state_mut(state)?;
    if let Some(value) = select_visualization(&sim, slot, &rule_key) {
        let visualization = &mut sim.spell_range_visualization;
        visualization.stored_slot = Some(slot);
        visualization.value = value;
        visualization.enabled = true;
    }
    Ok(0)
}

fn leave(state: &mut LuaState) -> LuaResult<u32> {
    let Some(slot) = read_slot(state, "LeaveActionButton")? else {
        return Ok(0);
    };
    let mut sim = borrow_state_mut(state)?;
    let visualization = &mut sim.spell_range_visualization;
    if visualization.stored_slot == Some(slot) {
        visualization.value = 0;
        visualization.enabled = false;
    }
    Ok(0)
}
