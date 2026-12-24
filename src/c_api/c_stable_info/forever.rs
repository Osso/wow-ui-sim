//! Bounded Camelot stable reads. Scenario defaults are simulator guesses, not native observations.

use std::collections::BTreeMap;

use crate::c_api::helpers::set_table_array;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_table, table_set};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// Supplied server records and best-guess, native UNKNOWN cost rows.
#[derive(Debug, Clone)]
pub struct StableReadState {
    pub owned_slots: u8,
    pub slot_costs: BTreeMap<u32, u64>,
    pub pets: BTreeMap<u32, PetInfo>,
}

impl StableReadState {
    // INFERRED: only the occupied current slot belongs to the Camelot active list.
    fn active_pet(&self) -> Option<&PetInfo> {
        self.pets
            .get(&CURRENT_PET_SLOT)
            .filter(|pet| pet.native_record_id != 0 && pet.native_flags & STABLED_RECORD_FLAG == 0)
    }
}

impl Default for StableReadState {
    fn default() -> Self {
        // Explicit empty, fully-unlocked scenario; capacity alone does not imply ownership.
        Self {
            owned_slots: 2,
            slot_costs: BTreeMap::new(),
            pets: BTreeMap::new(),
        }
    }
}

/// Cached Forever StableInfoDocumentation PetInfo fields; slotID comes from the map key.
#[derive(Debug, Clone)]
pub struct PetInfo {
    pub native_record_id: u32,
    pub native_flags: u8,
    pub icon: u32,
    pub name: String,
    pub level: u32,
    pub family_name: String,
    pub specialization: String,
    pub pet_type: String,
    pub pet_abilities: Vec<u32>,
    pub spec_abilities: Vec<u32>,
    pub display_id: u32,
    pub is_favorite: bool,
    pub is_exotic: bool,
    pub ui_model_scene_id: u32,
    pub pet_number: u32,
    pub creature_id: u32,
    pub spec_id: u32,
    pub loyalty_level: u32,
    pub loyalty_name: String,
    pub happiness_level: u32,
    pub experience: u32,
    pub experience_needed: u32,
}

// Native 70707 evidence: the retained row mask selects food ID minus one.
// The TSV is in food-ID order, which is an INFERRED presentation order.
const FAMILY_DIETS: &str = include_str!("../../../data/db2/wowforever-1.60.1.70707/FamilyDiet.tsv");

fn family_foods(family: &str) -> Vec<&'static str> {
    for row in FAMILY_DIETS.lines().skip(1) {
        let mut fields = row.splitn(4, '\t');
        let name = fields.nth(1);
        let mask = fields.next();
        let foods = fields.next();
        if name == Some(family) {
            // Zero mask has no entries; an empty name on a selected row is retained.
            return match (mask, foods) {
                (Some("0"), _) => Vec::new(),
                (_, Some(foods)) => foods.split(", ").collect(),
                _ => Vec::new(),
            };
        }
    }
    Vec::new()
}

fn food_types(state: &mut LuaState) -> LuaResult<u32> {
    let slot = u32::from_stack(state, 1)?;
    let foods = borrow_state(state)?
        .stable_reads
        .pets
        .get(&slot)
        .map(|pet| family_foods(&pet.family_name))
        .unwrap_or_default();
    let result = create_table(state);
    state.push(result);
    for (index, food) in foods.iter().enumerate() {
        let text = crate::lua_api::methods::create_string(state, food);
        set_table_array(state, result, index as i64 + 1, text);
    }
    Ok(1)
}

mod commands;

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    commands::register(state)?;
    let namespace = super::ensure_namespace(state, "C_StableInfo")?;
    // Forever StableInfoDocumentation.lua:73–86.
    table_set_rust_fn_static(state, namespace, "GetStablePetFoodTypes", food_types)?;
    // PTR StableInfoDocumentation.lua:11,37,64 declares the slot purchase too.
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Retail {
        table_set_rust_fn_static(state, namespace, "GetNumStableSlots", get_num_stable_slots)?;
        table_set_rust_fn_static(
            state,
            namespace,
            "GetNextStableSlotCost",
            get_next_slot_cost,
        )?;
        table_set_rust_fn_static(state, namespace, "BuyStableSlot", buy_stable_slot)?;
    }
    table_set_rust_fn_static(state, namespace, "GetNumStablePets", get_num_stable_pets)?;
    table_set_rust_fn_static(state, namespace, "GetStablePetInfo", get_stable_pet_info)?;
    // INFERRED: Forever StableInfoDocumentation.lua:103,130,155.
    table_set_rust_fn_static(state, namespace, "GetStabledPetList", get_stabled_pet_list)?;
    table_set_rust_fn_static(state, namespace, "IsPetFavorite", is_pet_favorite)?;
    table_set_rust_fn_static(state, namespace, "SetPetFavorite", set_pet_favorite)?;
    table_set_rust_fn_static(state, namespace, "SetPetSlot", set_pet_slot)?;
    table_set_rust_fn_static(state, namespace, "PickupStablePet", pickup_stable_pet)?;
    register_active_reads(state, namespace)
}

// Forever StableInfoDocumentation.lua:19–25,46–52,215–240.
fn register_active_reads(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "GetActivePetList", get_active_pet_list)?;
    table_set_rust_fn_static(state, namespace, "GetNumActivePets", get_num_active_pets)
}

fn get_active_pet_list(state: &mut LuaState) -> LuaResult<u32> {
    let pet = borrow_state(state)?.stable_reads.active_pet().cloned();
    let list = create_table(state);
    state.push(list);
    if let Some(pet) = pet {
        let row = pet_info_table(state, CURRENT_PET_SLOT, &pet);
        set_table_array(state, list, 1, row);
    }
    Ok(1)
}

fn get_num_active_pets(state: &mut LuaState) -> LuaResult<u32> {
    let count = usize::from(borrow_state(state)?.stable_reads.active_pet().is_some());
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn pickup_stable_pet(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::globals::real::cursor_model;
    use crate::lua_api::state::CursorInfo;
    let slot = u32::from_stack(state, 1)?;
    let occupied = borrow_state(state)?.stable_reads.pets.contains_key(&slot);
    if occupied {
        cursor_model::place(state, CursorInfo::StablePet { slot })?;
        cursor_model::legacy_changed(state);
    }
    Ok(0)
}

// Forever PetConstantsDocumentation.lua:51,54; one current pet plus two stable slots.
const MAX_STABLE_SLOTS: u8 = 2;
const CURRENT_PET_SLOT: u32 = 1;
const STABLED_RECORD_FLAG: u8 = 2;

// INFERRED: confirmed purchases debit the modeled wallet and unlock the next slot.
fn buy_stable_slot(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let owned = sim.stable_reads.owned_slots;
    if !sim.pet_stables_open || owned >= MAX_STABLE_SLOTS {
        return Ok(0);
    }
    let Some(cost) = sim.stable_reads.slot_costs.get(&(u32::from(owned) + 1)) else {
        return Ok(0);
    };
    let Ok(cost) = i64::try_from(*cost) else {
        return Ok(0);
    };
    if sim.player.money < cost {
        return Ok(0);
    }
    sim.player.money -= cost;
    sim.stable_reads.owned_slots += 1;
    drop(sim);
    crate::lua_api::script_helpers::fire_named_event_state(state, "PLAYER_MONEY", &[]);
    crate::lua_api::script_helpers::fire_named_event_state(state, "PET_STABLE_UPDATE", &[]);
    Ok(0)
}

fn set_pet_slot(state: &mut LuaState) -> LuaResult<u32> {
    let origin = u32::from_stack(state, 1)?;
    let destination = u32::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    let max = u32::from(sim.stable_reads.owned_slots.min(MAX_STABLE_SLOTS)) + CURRENT_PET_SLOT;
    if !sim.pet_stables_open || origin == destination || origin == 0 || destination == 0 {
        return Ok(0);
    }
    if origin > max || destination > max {
        return Ok(0);
    }
    let pets = &mut sim.stable_reads.pets;
    let Some(pet) = pets.remove(&origin) else {
        return Ok(0);
    };
    let other = pets.remove(&destination);
    pets.insert(destination, move_pet(pet, destination));
    if let Some(other) = other {
        pets.insert(origin, move_pet(other, origin));
    }
    drop(sim);
    crate::lua_api::script_helpers::fire_named_event_state(state, "PET_STABLE_UPDATE", &[]);
    Ok(0)
}

// INFERRED: the existing count/list producers classify stabled records by bit 2.
fn move_pet(mut pet: PetInfo, slot: u32) -> PetInfo {
    if slot == CURRENT_PET_SLOT {
        pet.native_flags &= !STABLED_RECORD_FLAG;
    } else {
        pet.native_flags |= STABLED_RECORD_FLAG;
    }
    pet
}

fn get_num_stable_slots(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.stable_reads.owned_slots;
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn get_next_slot_cost(state: &mut LuaState) -> LuaResult<u32> {
    let model = borrow_state(state)?;
    let stable = &model.stable_reads;
    let cost = stable
        .slot_costs
        .get(&(u32::from(stable.owned_slots) + 1))
        .copied()
        .unwrap_or(0);
    drop(model);
    state.push(Val::Num(cost as f64));
    Ok(1)
}

fn get_num_stable_pets(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?
        .stable_reads
        .pets
        .values()
        .filter(|pet| pet.native_record_id != 0 && pet.native_flags & 2 != 0)
        .count();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn get_stabled_pet_list(state: &mut LuaState) -> LuaResult<u32> {
    let pets = borrow_state(state)?.stable_reads.pets.clone();
    let list = create_table(state);
    state.push(list);
    for (index, (slot, pet)) in pets
        .iter()
        .filter(|(_, pet)| pet.native_record_id != 0 && pet.native_flags & 2 != 0)
        .enumerate()
    {
        let row = pet_info_table(state, *slot, pet);
        set_table_array(state, list, (index + 1) as i64, row);
    }
    Ok(1)
}

fn is_pet_favorite(state: &mut LuaState) -> LuaResult<u32> {
    let slot = u32::from_stack(state, 1)?;
    let favorite = borrow_state(state)?
        .stable_reads
        .pets
        .get(&slot)
        .is_some_and(|pet| pet.is_favorite);
    state.push(Val::Bool(favorite));
    Ok(1)
}

fn set_pet_favorite(state: &mut LuaState) -> LuaResult<u32> {
    let slot = u32::from_stack(state, 1)?;
    let favorite = bool::from_stack(state, 2)?;
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let Some(pet) = sim.stable_reads.pets.get_mut(&slot) else {
            return Ok(0);
        };
        let changed = pet.is_favorite != favorite;
        pet.is_favorite = favorite;
        changed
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

fn get_stable_pet_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1).map_err(|_| {
        rilua::runtime_error("Usage: local petInfo = C_StableInfo.GetStablePetInfo(index)")
    })?;
    let pet = {
        let model = borrow_state(state)?;
        u32::try_from(index)
            .ok()
            .filter(|index| *index > 0)
            .and_then(|index| model.stable_reads.pets.get(&index).cloned())
    };
    let result = match pet {
        Some(pet) => pet_info_table(state, index as u32, &pet),
        None => Val::Nil,
    };
    state.push(result);
    Ok(1)
}

fn pet_info_table(state: &mut LuaState, slot: u32, pet: &PetInfo) -> Val {
    let table = create_table(state);
    for (name, value) in [
        ("slotID", slot),
        ("icon", pet.icon),
        ("level", pet.level),
        ("displayID", pet.display_id),
        ("uiModelSceneID", pet.ui_model_scene_id),
        ("petNumber", pet.pet_number),
        ("creatureID", pet.creature_id),
        ("specID", pet.spec_id),
        ("loyaltyLevel", pet.loyalty_level),
        ("happinessLevel", pet.happiness_level),
        ("experience", pet.experience),
        ("experienceNeeded", pet.experience_needed),
    ] {
        table_set(state, table, name, Val::Num(value as f64));
    }
    for (name, value) in [
        ("name", pet.name.as_str()),
        ("familyName", pet.family_name.as_str()),
        ("specialization", pet.specialization.as_str()),
        ("type", pet.pet_type.as_str()),
        ("loyaltyName", pet.loyalty_name.as_str()),
    ] {
        let string = Val::Str(state.gc.intern_string(value.as_bytes()));
        table_set(state, table, name, string);
    }
    table_set(state, table, "isFavorite", Val::Bool(pet.is_favorite));
    table_set(state, table, "isExotic", Val::Bool(pet.is_exotic));
    for (name, values) in [
        ("petAbilities", &pet.pet_abilities),
        ("specAbilities", &pet.spec_abilities),
    ] {
        let array = create_table(state);
        for (index, value) in values.iter().enumerate() {
            set_table_array(state, array, (index + 1) as i64, Val::Num(*value as f64));
        }
        table_set(state, table, name, array);
    }
    table
}
