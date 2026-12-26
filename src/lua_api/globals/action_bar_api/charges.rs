//! `C_ActionBar.GetActionCharges` and `GetActionChargeDuration`: the spell of each action kind.
//! See `docs/specs/spell-recovery.md`.

use crate::c_api::action_macros::{MacroTarget, action_target};
use crate::c_api::action_slot::{self, read_action_slot};
use crate::c_api::item_spell::selected_use_spell;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// No value for a slot outside the range. Each slot inside it gives one table, also when it
/// is empty.
pub(super) fn get_action_charges(state: &mut LuaState) -> LuaResult<u32> {
    let Some(slot) = read_action_slot(state, &action_slot::CHARGES)? else {
        return Ok(0);
    };
    let spell_id = action_spell(state, slot)?;
    crate::c_api::charge_state::push_action_charge_info(state, spell_id)
}

/// INFERRED: the duration has the same action sources as `GetActionCharges`.
pub(super) fn get_action_charge_duration(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = match super::stack_slot(state) {
        Some(slot) => action_spell(state, slot)?,
        None => None,
    };
    crate::c_api::charge_state::push_charge_duration(state, spell_id)
}

fn action_spell(state: &mut LuaState, slot: u32) -> LuaResult<Option<u32>> {
    Ok(match action_target(state, slot)? {
        Some(MacroTarget::Spell(spell)) => Some(spell),
        Some(MacroTarget::Item(item)) => item_spell(item),
        Some(MacroTarget::EquipmentSet(_)) | None => None,
    })
}

fn item_spell(item: u32) -> Option<u32> {
    selected_use_spell(item).map(|(spell, _)| spell)
}
