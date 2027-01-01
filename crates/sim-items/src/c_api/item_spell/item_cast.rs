//! The use of an item: the checks of the item, the cast of its use spell, and its cooldown.
//! See `docs/specs/item-use.md`.

use super::item_charges::{charges_left, full_charges};
use super::item_equip::identity_at;
use crate::c_api::item_location::ItemSlot;
use crate::lua_api::globals::state_backed_queries::dispatch_named_game_error;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::SimState;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub(crate) use sim_base::c_api::item_spell::item_cast::running_item_cooldown;

/// The milliseconds until the running cooldown of the item ends.
pub(crate) fn item_cooldown_left_ms(sim: &SimState, item_id: u32) -> Option<u64> {
    let (start, duration) = running_item_cooldown(sim, item_id)?;
    let seconds = start + duration - sim.clock_elapsed().as_secs_f64();
    Some((seconds * 1000.0).round() as u64).filter(|left| *left > 0)
}

/// VERIFIED on Retail and Mists (clean room answer 309, C): an error and no cast event.
pub fn refuse_without_charge(
    state: &mut LuaState,
    item_id: u32,
    slot: ItemSlot,
) -> LuaResult<bool> {
    let refused = has_no_charge_left(&*borrow_state(state)?, item_id, slot);
    if refused {
        dispatch_named_game_error(
            state,
            "LE_GAME_ERR_SPELL_FAILED_S",
            "SPELL_FAILED_NO_CHARGES_REMAIN",
        )?;
    }
    Ok(refused)
}

/// Only an item that stays after its last charge can have none.
fn has_no_charge_left(sim: &SimState, item_id: u32, slot: ItemSlot) -> bool {
    full_charges(item_id) > 0 && charges_left(sim, item_id, identity_at(sim, slot)) == 0
}
