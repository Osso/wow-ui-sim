//! Explicit modern stable-slot observations, independent of active-list membership.
//! Retail StableInfoDocumentation.lua:66–79,193–214; PTR:88–101,215–241.

use super::active_list::{decode_record, project_record};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_table, table_get};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::Ptr) {
        let namespace = super::ensure_namespace(state, "C_StableInfo")?;
        table_set_rust_fn_static(state, namespace, "GetStablePetInfo", query_slot)?;
        if ACTIVE.uses_retail_model() {
            register_stabled_list(state, namespace)?;
        }
    }
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    let supplied = matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::Wrath
    );
    if !supplied && !cfg!(classic_client_api) {
        return Ok(builder);
    }
    builder
        .set_function("SetStablePetInfo", supply_slot)?
        .set_function("ClearStablePetInfo", clear_slot)
}

// INFERRED: Retail StableInfoDocumentation.lua:42,81,108,133.
// PetConstantsDocumentation.lua: active slots are 1 through 5.
const RETAIL_ACTIVE_SLOTS: u32 = 5;

fn register_stabled_list(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    for (name, function) in [
        ("GetNumStablePets", count_stabled as rilua::RustFn),
        ("GetStabledPetList", get_stabled_list),
        ("IsPetFavorite", is_favorite),
        ("SetPetFavorite", set_favorite),
        ("SetPetSlot", set_pet_slot),
        ("PickupStablePet", pickup_stable_pet),
    ] {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

fn stabled_pets(sim: &crate::lua_api::state::SimState) -> Vec<super::active_list::PetInfo> {
    let mut pets: Vec<_> = sim
        .stable_pet_slots
        .iter()
        .filter(|(slot, _)| **slot > RETAIL_ACTIVE_SLOTS)
        .filter_map(|(_, pet)| pet.clone())
        .collect();
    pets.sort_by_key(|pet| pet.slot());
    pets
}

fn pickup_stable_pet(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::globals::real::cursor_model;
    use crate::lua_api::state::CursorInfo;
    let slot = read_slot(state)?;
    let occupied = borrow_state(state)?
        .stable_pet_slots
        .get(&slot)
        .is_some_and(Option::is_some);
    if occupied {
        cursor_model::place(state, CursorInfo::StablePet { slot })?;
        cursor_model::legacy_changed(state);
    }
    Ok(0)
}

fn count_stabled(state: &mut LuaState) -> LuaResult<u32> {
    let count = stabled_pets(&*borrow_state(state)?).len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn get_stabled_list(state: &mut LuaState) -> LuaResult<u32> {
    let pets = stabled_pets(&*borrow_state(state)?);
    let array = create_table(state);
    state.push(array);
    for (index, pet) in pets.iter().enumerate() {
        let row = project_record(state, pet);
        crate::c_api::helpers::set_table_array(state, array, (index + 1) as i64, row);
    }
    Ok(1)
}

fn is_favorite(state: &mut LuaState) -> LuaResult<u32> {
    let slot = read_slot(state)?;
    let favorite = {
        let sim = borrow_state(state)?;
        let pet = sim.stable_pet_slots.get(&slot).and_then(Option::as_ref);
        let active = sim
            .stable_active_pets
            .iter()
            .flatten()
            .find(|pet| pet.slot() == slot);
        pet.or(active).is_some_and(|pet| pet.favorite())
    };
    state.push(Val::Bool(favorite));
    Ok(1)
}

fn set_favorite(state: &mut LuaState) -> LuaResult<u32> {
    let slot = read_slot(state)?;
    let favorite = bool::from_stack(state, 2)?;
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let stabled = sim
            .stable_pet_slots
            .get_mut(&slot)
            .and_then(Option::as_mut)
            .is_some_and(|pet| pet.set_favorite(favorite));
        let active = sim
            .stable_active_pets
            .iter_mut()
            .flatten()
            .find(|pet| pet.slot() == slot)
            .is_some_and(|pet| pet.set_favorite(favorite));
        stabled || active
    };
    if changed {
        crate::lua_api::script_helpers::fire_named_event_state(
            state,
            "PET_STABLE_FAVORITES_UPDATED",
            &[],
        );
    }
    Ok(0)
}

fn query_slot(state: &mut LuaState) -> LuaResult<u32> {
    let slot = read_slot(state)?;
    let observation = borrow_state(state)?.stable_pet_slots.get(&slot).cloned();
    let observation = observation.ok_or_else(|| {
        runtime_error(format!(
            "native-unknown: C_StableInfo.GetStablePetInfo has no supplied observation for slot {slot} or documented default"
        ))
    })?;
    let result = match observation {
        Some(pet) => project_record(state, &pet),
        None => Val::Nil,
    };
    state.push(result);
    Ok(1)
}

fn supply_slot(state: &mut LuaState) -> LuaResult<u32> {
    let slot = read_slot(state)?;
    let row = stack_val(state, 2);
    let observation = if matches!(row, Val::Nil) {
        None
    } else {
        let pet = decode_record(state, row)?;
        if table_get(state, row, "slotID") != Val::Num(f64::from(slot)) {
            return Err(runtime_error("PetInfo.slotID must match the supplied slot"));
        }
        Some(pet)
    };
    borrow_state_mut(state)?
        .stable_pet_slots
        .insert(slot, observation);
    Ok(0)
}

fn clear_slot(state: &mut LuaState) -> LuaResult<u32> {
    let slot = read_slot(state)?;
    borrow_state_mut(state)?.stable_pet_slots.remove(&slot);
    Ok(0)
}

fn read_slot(state: &LuaState) -> LuaResult<u32> {
    // Wrath numbers the current pet as slot 0. Elsewhere it is slot 1, and the readers take
    // index 0 for it (`Classic/PetStable.lua:148`), so a record under 0 is never read.
    let first = if ACTIVE == ClientProfile::Wrath {
        0.0
    } else {
        1.0
    };
    match stack_val(state, 1) {
        Val::Num(slot) if slot >= first && slot <= f64::from(u32::MAX) && slot.fract() == 0.0 => {
            Ok(slot as u32)
        }
        _ => Err(runtime_error(
            "stable slot must be a positive integral luaIndex",
        )),
    }
}

// StableInfoDocumentation.lua:144,183; the original swap callback records the
// selection after issuing this call, so acknowledge at the next timer boundary.
fn set_pet_slot(state: &mut LuaState) -> LuaResult<u32> {
    let origin = read_slot(state)?;
    let destination = u32::from_stack(state, 2)?;
    let changed = swap_pet_slots(&mut *borrow_state_mut(state)?, origin, destination);
    if changed {
        crate::lua_api::timer_layout::defer_rust_event(state, stable_update, "PET_STABLE_UPDATE")?;
    }
    Ok(0)
}

pub(super) fn stable_update(state: &mut LuaState) -> LuaResult<u32> {
    crate::lua_api::script_helpers::fire_named_event_state(state, "PET_STABLE_UPDATE", &[]);
    Ok(0)
}

fn swap_pet_slots(
    sim: &mut crate::lua_api::state::SimState,
    source: u32,
    destination: u32,
) -> bool {
    if source == destination || destination == 0 {
        return false;
    }
    let Some(Some(mut pet)) = sim.stable_pet_slots.get(&source).cloned() else {
        return false;
    };
    let Some(mut other) = sim.stable_pet_slots.get(&destination).cloned() else {
        return false;
    };
    pet.set_slot(destination);
    if let Some(other) = &mut other {
        other.set_slot(source);
    }
    update_active_slots(sim, source, destination, &pet, other.as_ref());
    sim.stable_pet_slots.insert(source, other);
    sim.stable_pet_slots.insert(destination, Some(pet));
    true
}

fn update_active_slots(
    sim: &mut crate::lua_api::state::SimState,
    source: u32,
    destination: u32,
    pet: &super::active_list::PetInfo,
    other: Option<&super::active_list::PetInfo>,
) {
    let Some(active) = &mut sim.stable_active_pets else {
        return;
    };
    active.retain(|p| p.slot() != source && p.slot() != destination);
    active.extend(
        [Some(pet), other]
            .into_iter()
            .flatten()
            .filter(|p| p.slot() <= RETAIL_ACTIVE_SLOTS)
            .cloned(),
    );
    active.sort_by_key(|pet| pet.slot());
}
