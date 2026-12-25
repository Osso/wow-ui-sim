//! Where a pet ability is: on the action bars of the player and on the pet bar.
//!
//! `ActionBarFrameDocumentation.lua` declares the four functions for every client with API
//! documentation. The two list functions return nothing without a match (`MayReturnNothing`), and
//! `ActionButtonUtil.GetActionBarsForPetAction` relies on that. The argument is a packed pet action
//! (clean-room answer 162, points 4 and 5).

use super::*;
use crate::c_api::action_slot::ACTION_SLOT_COUNT;
use crate::c_api::c_action_bar_spell_slots::effective_slot_spell;
use crate::c_api::c_spell::autocast::{pet_slot, update_pet_autocast};
use crate::c_api::helpers::set_table_array;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::real::pet_spell_book::actions;
use crate::lua_bridge::FromStack;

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
        .filter(|&(&slot, _)| slot <= ACTION_SLOT_COUNT)
        .filter(|&(_, &spell_id)| {
            sim.pet.spell(spell_id).is_some()
                && actions::is_same_action(actions::ability_action(spell_id), action_id)
        })
        .map(|(&slot, _)| slot)
        .collect();
    slots.sort_unstable();
    Ok(restrict_to_set(state, slots, SlotKind::PlayerBar))
}

/// VERIFIED on Mists and Retail, INFERRED on the others: without an active pet there is no search.
fn pet_bar_slots(state: &LuaState) -> LuaResult<Vec<u32>> {
    let action_id = u32::from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    if !sim.pet.is_present() {
        return Ok(Vec::new());
    }
    let slots: Vec<u32> = (1..)
        .zip(sim.pet_actions.iter())
        .filter(|(_, slot)| actions::holds_action(slot, action_id))
        .map(|(index, _)| index)
        .collect();
    Ok(restrict_to_set(state, slots, SlotKind::PetBar))
}

#[derive(Clone, Copy)]
enum SlotKind {
    PlayerBar,
    PetBar,
}

/// The second argument is an `Enum.ActionBarSet`. INFERRED: the pet bar splits at its gamepad part.
#[cfg(feature = "client-wowforever")]
fn restrict_to_set(state: &LuaState, mut slots: Vec<u32>, kind: SlotKind) -> Vec<u32> {
    use crate::c_api::c_gamepad_ui::{is_pet_storage_slot, is_player_storage_slot, set_includes};
    let is_gamepad: fn(u32) -> bool = match kind {
        SlotKind::PlayerBar => is_player_storage_slot,
        SlotKind::PetBar => is_pet_storage_slot,
    };
    let set = stack_val(state, 2);
    slots.retain(|&slot| set_includes(set, is_gamepad(slot)));
    slots
}

/// PTR has the set too; it has no gamepad storage in the simulator yet.
#[cfg(not(feature = "client-wowforever"))]
fn restrict_to_set(_state: &LuaState, slots: Vec<u32>, _kind: SlotKind) -> Vec<u32> {
    slots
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

/// The pet bar slot with the pet spell of the action slot in the first argument.
///
/// INFERRED: an action slot with a spell of the pet book is a pet action, and its autocast is the
/// one of the pet bar. A pet spell on no pet bar slot has no autocast state in the simulator.
fn pet_action_in_slot(state: &LuaState) -> LuaResult<Option<usize>> {
    let spell_id = {
        let sim = borrow_state(state)?;
        stack_slot(state)
            .and_then(|slot| effective_slot_spell(&sim, slot))
            .filter(|&spell_id| sim.pet.spell(spell_id).is_some())
    };
    spell_id.map_or(Ok(None), |spell_id| pet_slot(state, spell_id))
}

/// `(isAutoCast, isEnabled)` of the action slot in the first argument.
fn autocast_state(state: &LuaState) -> LuaResult<(bool, bool)> {
    let Some(index) = pet_action_in_slot(state)? else {
        return Ok((false, false));
    };
    let sim = borrow_state(state)?;
    let slot = &sim.pet_actions[index];
    let is_auto_cast = slot.auto_cast_allowed;
    Ok((is_auto_cast, is_auto_cast && slot.auto_cast_enabled))
}

pub(super) fn is_auto_cast_pet_action(state: &mut LuaState) -> LuaResult<u32> {
    let (is_auto_cast, _) = autocast_state(state)?;
    push_bool(state, is_auto_cast)
}

pub(super) fn is_enabled_auto_cast_pet_action(state: &mut LuaState) -> LuaResult<u32> {
    let (_, is_enabled) = autocast_state(state)?;
    push_bool(state, is_enabled)
}

/// `ActionButton.lua:1376`: a right-click on a pet action. `PET_BAR_UPDATE` follows.
pub(super) fn toggle_auto_cast_pet_action(state: &mut LuaState) -> LuaResult<u32> {
    if let Some(index) = pet_action_in_slot(state)? {
        let (_, is_enabled) = autocast_state(state)?;
        update_pet_autocast(state, index, !is_enabled)?;
    }
    Ok(0)
}
