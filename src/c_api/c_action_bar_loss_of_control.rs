//! Retail 12.0.5 action LoC snapshots over existing slot and spell inputs.
//! Inactive misses and verbatim flags are inferred policies.

use super::action_slot::{self, read_action_slot};
use super::charge_state::cooldown_is_secret;
use super::loss_of_control::push_loss_of_control_info;
use crate::lua_api::LossOfControlInfo;
use crate::lua_api::methods::borrow_state;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(crate) fn get_action_loss_of_control_cooldown_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(slot) = read_action_slot(state, &action_slot::LOSS_OF_CONTROL)? else {
        return Ok(0);
    };
    let (info, restricted) = read_snapshot(state, slot)?;
    push_loss_of_control_info(state, &info, restricted)
}

fn read_snapshot(state: &LuaState, slot: u32) -> LuaResult<(LossOfControlInfo, bool)> {
    let sim = borrow_state(state)?;
    let spell_id = super::spell_overrides::slot_spell(&sim, slot);
    let info = spell_id
        .and_then(|spell| sim.spell_loss_of_control.get(&spell))
        .cloned()
        .unwrap_or(LossOfControlInfo {
            start_time: 0.0,
            duration: 0.0,
            mod_rate: 1.0,
            is_active: false,
            should_replace_normal_cooldown: false,
        });
    Ok((info, cooldown_is_secret(&sim, spell_id)))
}
