//! Where a pet ability is: on the action bars of the player and on the pet bar.
//!
//! `ActionBarFrameDocumentation.lua` declares the four functions for every client with API
//! documentation. The two list functions return nothing without a match (`MayReturnNothing`), and
//! `ActionButtonUtil.GetActionBarsForPetAction` relies on that. The argument is a packed pet action
//! (clean-room answer 162, points 4 and 5).

use super::*;
use crate::c_api::helpers::set_table_array;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::real::pet_spell_book::actions;
use crate::lua_bridge::FromStack;

/// VERIFIED on Retail: the last action slot that the search reads.
const LAST_ACTION_SLOT: u32 = 228;

/// VERIFIED on Mists: the functions do not search the player bars and find nothing. INFERRED: an
/// action slot with a spell of the pet book holds the pet action of that spell.
fn player_bar_slots(state: &LuaState) -> LuaResult<Vec<u32>> {
    let action_id = u32::from_stack(state, 1)?;
    if ACTIVE == ClientProfile::Mists {
        return Ok(Vec::new());
    }
    let sim = borrow_state(state)?;
    let mut slots: Vec<u32> = sim
        .action_bars
        .iter()
        .filter(|&(&slot, _)| slot <= LAST_ACTION_SLOT)
        .filter(|&(_, &spell_id)| {
            sim.pet.spell(spell_id).is_some()
                && actions::is_same_action(actions::ability_action(spell_id), action_id)
        })
        .map(|(&slot, _)| slot)
        .collect();
    slots.sort_unstable();
    Ok(slots)
}

/// VERIFIED on Mists and Retail, INFERRED on the others: without an active pet there is no search.
fn pet_bar_slots(state: &LuaState) -> LuaResult<Vec<u32>> {
    let action_id = u32::from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    if !sim.pet.is_present() {
        return Ok(Vec::new());
    }
    Ok((1..)
        .zip(sim.pet_actions.iter())
        .filter(|(_, slot)| actions::holds_action(slot, action_id))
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
