//! A spell of the pet that is on no pet bar slot. See `docs/specs/pet-spell-book.md`.

use super::recovery::CooldownNotice;
use super::reserve_cast_id;
use crate::c_api::cooldown_duration::running_spell_cooldown;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::spellcast_events::fire_pet_cast_event;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// INFERRED: the cast is instant, and it neither uses nor waits for the global cooldown of the
/// player. A spell with a running cooldown fails.
pub(crate) fn execute_pet_spell(state: &mut LuaState, spell_id: u32) -> LuaResult<()> {
    let cast_id = reserve_cast_id(state)?;
    let is_ready = {
        let sim = borrow_state(state)?;
        let now = sim.clock_elapsed().as_secs_f64();
        running_spell_cooldown(&sim, spell_id, now).is_none()
    };
    if !is_ready {
        fire_pet_cast_event(state, "UNIT_SPELLCAST_FAILED", cast_id, spell_id);
        return Ok(());
    }
    fire_pet_cast_event(state, "UNIT_SPELLCAST_SUCCEEDED", cast_id, spell_id);
    let mut notice = CooldownNotice::default();
    notice.start_spell_cooldowns(&mut *borrow_state_mut(state)?, spell_id);
    notice.publish(state);
    Ok(())
}
