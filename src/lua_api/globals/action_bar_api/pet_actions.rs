//! Where a pet ability is: on the action bars of the player and on the pet bar.
//!
//! `ActionBarFrameDocumentation.lua` declares the four functions for every client with API
//! documentation. The two list functions return nothing without a match (`MayReturnNothing`), and
//! `ActionButtonUtil.GetActionBarsForPetAction` relies on that. INFERRED: the pet action ID is the
//! low 24 bits of the action, which is the spell ID of an ability.

use super::*;
use crate::c_api::helpers::set_table_array;
use crate::lua_api::state::PetActionSlot;
use crate::lua_bridge::FromStack;

const PET_ACTION_ID_MASK: u32 = 0x00FF_FFFF;

fn player_bar_slots(state: &LuaState) -> LuaResult<Vec<u32>> {
    let action_id = u32::from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    if sim.pet.spell(action_id).is_none() {
        return Ok(Vec::new());
    }
    let mut slots: Vec<u32> = sim
        .action_bars
        .iter()
        .filter(|&(_, &spell_id)| spell_id == action_id)
        .map(|(&slot, _)| slot)
        .collect();
    slots.sort_unstable();
    Ok(slots)
}

fn is_pet_action(slot: &PetActionSlot, action_id: u32) -> bool {
    let packed_id = slot.packed_action & PET_ACTION_ID_MASK;
    slot.has_action
        && (slot.spell_id == Some(action_id) || (packed_id != 0 && packed_id == action_id))
}

fn pet_bar_slots(state: &LuaState) -> LuaResult<Vec<u32>> {
    let action_id = u32::from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    Ok((1..)
        .zip(sim.pet_actions.iter())
        .filter(|(_, slot)| is_pet_action(slot, action_id))
        .map(|(index, _)| index)
        .collect())
}

fn push_slots(state: &mut LuaState, slots: &[u32]) -> LuaResult<u32> {
    if slots.is_empty() {
        return Ok(0);
    }
    let table = create_table(state);
    for (index, &slot) in (1..).zip(slots) {
        set_table_array(state, table, index, Val::Num(f64::from(slot)));
    }
    state.push(table);
    Ok(1)
}

pub(super) fn find_pet_action_buttons(state: &mut LuaState) -> LuaResult<u32> {
    let slots = player_bar_slots(state)?;
    push_slots(state, &slots)
}

pub(super) fn has_pet_action_buttons(state: &mut LuaState) -> LuaResult<u32> {
    let found = !player_bar_slots(state)?.is_empty();
    push_bool(state, found)
}

pub(super) fn get_pet_action_pet_bar_indices(state: &mut LuaState) -> LuaResult<u32> {
    let slots = pet_bar_slots(state)?;
    push_slots(state, &slots)
}

pub(super) fn has_pet_action_pet_bar_indices(state: &mut LuaState) -> LuaResult<u32> {
    let found = !pet_bar_slots(state)?.is_empty();
    push_bool(state, found)
}
