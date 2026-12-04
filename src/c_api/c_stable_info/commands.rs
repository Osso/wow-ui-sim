//! Retail stable mutations operate on the supplied pet number, not list order.

use super::{active_list::PetInfo, pet_info::stable_update, pet_spec_infos};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::SimState;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let pet = super::ensure_namespace(state, "C_PetInfo")?;
    let spec = super::ensure_namespace(state, "C_SpecializationInfo")?;
    // PetInfoDocumentation.lua:66,80; SpecializationInfoDocumentation.lua:346.
    for (namespace, name, handler) in [
        (pet, "PetRename", rename as RustFn),
        (pet, "PetAbandon", release),
        (spec, "SetPetSpecialization", set_specialization),
    ] {
        table_set_rust_fn_static(state, namespace, name, handler)?;
    }
    Ok(())
}

fn rename(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let Some(number) = Option::<u32>::from_stack(state, 2)? else {
        return Ok(0);
    };
    if name.trim().is_empty() {
        return Ok(0);
    }
    let changed = update_pet(&mut *borrow_state_mut(state)?, number, |pet| {
        pet.rename(&name)
    });
    notify_change(state, changed)
}

fn set_specialization(state: &mut LuaState) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1)?;
    let Some(number) = Option::<u32>::from_stack(state, 2)? else {
        return Ok(0);
    };
    let spec = pet_spec_infos::find_spec(&*borrow_state(state)?, index);
    let Some(spec) = spec else { return Ok(0) };
    let changed = update_pet(&mut *borrow_state_mut(state)?, number, |pet| {
        pet.apply_spec(&spec)
    });
    notify_change(state, changed)
}

fn update_pet(sim: &mut SimState, number: u32, mut update: impl FnMut(&mut PetInfo)) -> bool {
    let stable = sim.stable_pet_slots.values_mut().filter_map(Option::as_mut);
    let active = sim.stable_active_pets.iter_mut().flatten();
    let mut changed = false;
    for pet in stable.chain(active).filter(|pet| pet.number() == number) {
        update(pet);
        changed = true;
    }
    changed
}

fn release(state: &mut LuaState) -> LuaResult<u32> {
    let Some(number) = Option::<u32>::from_stack(state, 1)? else {
        return Ok(0);
    };
    let changed = remove_pet(&mut *borrow_state_mut(state)?, number);
    notify_change(state, changed)
}

fn remove_pet(sim: &mut SimState, number: u32) -> bool {
    let mut removed = false;
    for slot in sim.stable_pet_slots.values_mut() {
        if slot.as_ref().is_some_and(|pet| pet.number() == number) {
            *slot = None;
            removed = true;
        }
    }
    if let Some(active) = sim.stable_active_pets.as_mut() {
        let count = active.len();
        active.retain(|pet| pet.number() != number);
        removed |= active.len() != count;
    }
    removed
}

fn notify_change(state: &mut LuaState, changed: bool) -> LuaResult<u32> {
    if changed {
        crate::lua_api::timer_layout::defer_rust_event(state, stable_update, "PET_STABLE_UPDATE")?;
    }
    Ok(0)
}
