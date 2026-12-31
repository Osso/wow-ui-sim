//! The model scene of character creation: the character and its auxiliary models (pets and
//! other shapes next to it).
//! Permanent gap: the simulator renders no 3D models, so only the model indices exist.

use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::timer_layout::defer_rust_event;
use crate::lua_bridge::FromStack;
use rilua::{LuaResult, RustFn, Val, vm::state::LuaState};

pub(crate) const MEMBERS: &[(&str, RustFn)] = &[
    ("CreateAuxModel", create_aux_model),
    ("DestroyAuxModel", destroy_aux_model),
    ("EquipWeaponsOnAuxModel", unrendered_model_call),
    ("PlaySpellVisualKitOnAuxModel", unrendered_model_call),
    ("SetAuxModelHiddenState", unrendered_model_call),
    ("SetCharCustomizeFrame", unrendered_model_call),
    ("SetCharCustomizeBackground", unrendered_model_call),
    ("PlayClassIdleAnimationOnCharacter", unrendered_model_call),
    (
        "PlayCustomizationIdleAnimationOnCharacter",
        unrendered_model_call,
    ),
];

/// The state of one model index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuxSlot {
    Free,
    Used,
    /// The client frees the index later, not inside the call.
    Destroyed,
}

/// Known gap: the client also gives nil for an unknown display ID; no display table is here.
fn create_aux_model(state: &mut LuaState) -> LuaResult<u32> {
    if i32::from_stack(state, 1)? <= 0 {
        state.push(Val::Nil);
        return Ok(1);
    }
    let index = {
        let mut sim = borrow_state_mut(state)?;
        take_lowest_free(&mut sim.character_creation.aux_models)
    };
    state.push(Val::Num(index as f64));
    Ok(1)
}

fn take_lowest_free(slots: &mut Vec<AuxSlot>) -> usize {
    let free = slots.iter().position(|slot| *slot == AuxSlot::Free);
    let index = free.unwrap_or(slots.len());
    if index == slots.len() {
        slots.push(AuxSlot::Used);
    }
    slots[index] = AuxSlot::Used;
    index
}

fn destroy_aux_model(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)? as usize;
    if let Some(slot) = borrow_state_mut(state)?
        .character_creation
        .aux_models
        .get_mut(index)
    {
        *slot = AuxSlot::Destroyed;
    }
    defer_rust_event(state, free_destroyed, "destroy-aux-model")?;
    Ok(0)
}

fn free_destroyed(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let slots = sim.character_creation.aux_models.iter_mut();
    for slot in slots.filter(|slot| **slot == AuxSlot::Destroyed) {
        *slot = AuxSlot::Free;
    }
    Ok(0)
}

fn unrendered_model_call(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}
