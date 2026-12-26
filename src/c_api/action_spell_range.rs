//! Supplied spell/target range snapshots shared by profile-specific API adapters.
use crate::lua_api::methods::{borrow_state_mut, val_to_string};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use std::collections::HashMap;

#[derive(Debug, Default)]
pub struct ActionSpellRange {
    pub has_range_requirements: bool,
    pub in_range_by_guid: HashMap<String, bool>,
}

pub(crate) fn lookup_range(sim: &crate::lua_api::SimState, slot: u32, unit: &str) -> Option<bool> {
    supplied_range(sim, *sim.action_bars.get(&slot)?, unit)
}

/// The supplied value for `spell_id` and the unit that the token names now.
pub(crate) fn supplied_range(
    sim: &crate::lua_api::SimState,
    spell_id: u32,
    unit: &str,
) -> Option<bool> {
    let range = sim.action_spell_ranges.get(&spell_id)?;
    let target = crate::lua_api::globals::targeting_verbs::resolve_unit_snapshot(sim, unit)?;
    range.in_range_by_guid.get(&target.guid).copied()
}

/// `A_Admin.SetSpellInRange(spellID, unit, inRange)`: whether `unit` is in range of the spell.
/// Nil clears the value, and then the spell has no range check for that unit.
pub(crate) fn set_spell_in_range(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = read_spell_id(state)?;
    let in_range = match stack_val(state, 3) {
        Val::Nil => None,
        Val::Bool(value) => Some(value),
        _ => return Err(argument_error("inRange must be a boolean or nil")),
    };
    let unit = val_to_string(state, stack_val(state, 2))
        .ok_or_else(|| argument_error("unit must be a unit token"))?;
    let mut sim = borrow_state_mut(state)?;
    let guid = crate::lua_api::globals::targeting_verbs::resolve_unit_snapshot(&sim, &unit)
        .ok_or_else(|| argument_error("the unit does not exist"))?
        .guid;
    supply_range(&mut sim.action_spell_ranges, spell_id, guid, in_range);
    Ok(0)
}

fn read_spell_id(state: &LuaState) -> LuaResult<u32> {
    match stack_val(state, 1) {
        Val::Num(id) if id.fract() == 0.0 && (1.0..=f64::from(u32::MAX)).contains(&id) => {
            Some(id as u32)
        }
        _ => None,
    }
    .filter(|&id| crate::spell_lookup::spell_exists(id))
    .ok_or_else(|| argument_error("spellID must be a spell of this client"))
}

fn argument_error(message: &str) -> rilua::LuaError {
    runtime_error(format!("A_Admin.SetSpellInRange: {message}"))
}

/// A spell without a value for any unit has no record, as before the first input.
fn supply_range(
    ranges: &mut HashMap<u32, ActionSpellRange>,
    spell_id: u32,
    guid: String,
    in_range: Option<bool>,
) {
    if let Some(value) = in_range {
        let range = ranges.entry(spell_id).or_default();
        range.has_range_requirements = true;
        range.in_range_by_guid.insert(guid, value);
    } else if let Some(range) = ranges.get_mut(&spell_id) {
        range.in_range_by_guid.remove(&guid);
        if range.in_range_by_guid.is_empty() {
            ranges.remove(&spell_id);
        }
    }
}
