//! Forever pet commands over the stable's pet-number records.
use super::CURRENT_PET_SLOT;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state::{PetActionSlot, SimState};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::{LuaResult, vm::state::LuaState};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let ns = crate::c_api::ensure_namespace(state, "C_PetInfo")?;
    // Forever PetInfoDocumentation.lua:140,154.
    table_set_rust_fn_static(state, ns, "PetRename", rename)?;
    table_set_rust_fn_static(state, ns, "PetAbandon", abandon)
}

// INFERRED from the original confirmation routes: an omitted number refers to
// the summoned pet, not an arbitrary stable slot.
fn find_slot(sim: &SimState, number: Option<u32>) -> Option<u32> {
    match number {
        Some(number) => sim
            .stable_reads
            .pets
            .iter()
            .find(|(_, pet)| pet.pet_number == number)
            .map(|(&slot, _)| slot),
        None => sim.pet.icon.as_ref().map(|_| CURRENT_PET_SLOT),
    }
}

fn rename(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let number = Option::<u32>::from_stack(state, 2)?;
    if name.trim().is_empty() {
        return Ok(0);
    }
    let Some(slot) = find_slot(&*borrow_state(state)?, number) else {
        return Ok(0);
    };
    let mut sim = borrow_state_mut(state)?;
    let Some(pet) = sim.stable_reads.pets.get_mut(&slot) else {
        return Ok(0);
    };
    pet.name = name;
    drop(sim);
    fire_named_event_state(state, "PET_STABLE_UPDATE", &[]);
    Ok(0)
}

fn abandon(state: &mut LuaState) -> LuaResult<u32> {
    let number = Option::<u32>::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    let Some(slot) = find_slot(&sim, number) else {
        return Ok(0);
    };
    let summoned = slot == CURRENT_PET_SLOT && sim.pet.icon.is_some();
    if summoned && !sim.pet.can_abandon {
        return Ok(0);
    }
    let removed = sim.stable_reads.pets.remove(&slot).is_some();
    if summoned {
        sim.pet = Default::default();
        sim.pet_actions.fill(PetActionSlot::default());
        sim.usability_watch.mark_dirty();
    }
    drop(sim);
    if removed || summoned {
        fire_named_event_state(state, "PET_STABLE_UPDATE", &[]);
    }
    Ok(0)
}
