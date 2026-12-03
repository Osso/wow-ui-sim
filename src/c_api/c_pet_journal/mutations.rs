//! Retail Pet Journal collection and loadout mutations from the original consumer.

use crate::lua_api::globals::real::cursor_model;
#[cfg(feature = "client-retail")]
use crate::lua_api::methods::create_string;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state::{CursorInfo, SimState};
use crate::lua_api::state_types::PetData;
use crate::lua_bridge::{FromStack, IntoStack, stack_val, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

// Blizzard_PetCollection.lua:2 declares MAX_ACTIVE_PETS = 3.
#[cfg(feature = "client-retail")]
const LOADOUT_SIZE: usize = 3;

#[derive(Debug, Clone, Default)]
#[cfg(feature = "client-retail")]
pub(crate) struct PetJournalState {
    pub(super) filters: PetFilters,
    loadout: [Option<LoadoutPet>; LOADOUT_SIZE],
}

#[derive(Debug, Clone)]
#[cfg(feature = "client-retail")]
struct LoadoutPet {
    id: String,
    abilities: [u32; 3],
}

// LE_PET_JOURNAL_FILTER_* from enum_data/missing_constants.lua:1312–1315.
// The default exposes the complete stock journal; the native defaults are unknown.
#[derive(Debug, Clone, PartialEq, Eq)]
#[cfg(feature = "client-retail")]
pub(super) struct PetFilters([bool; 4]);

#[cfg(feature = "client-retail")]
impl Default for PetFilters {
    fn default() -> Self {
        Self([true; 4])
    }
}

#[cfg(feature = "client-retail")]
impl PetFilters {
    pub(super) fn includes(&self, pet: &PetData) -> bool {
        let collection_filter = if pet.is_collected { 0 } else { 1 };
        let battle_filter = if pet.quality > 0 { 2 } else { 3 };
        self.0[collection_filter] && self.0[battle_filter]
    }
}

pub(super) fn register_collection(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    for (name, function) in [
        ("SetFavorite", set_favorite as rilua::RustFn),
        ("PetIsFavorite", is_favorite),
        ("HasFavoritePets", has_favorites),
        ("PickupPet", pickup_pet),
    ] {
        table_set_rust_fn_static(state, ns, name, function)?;
    }
    Ok(())
}

#[cfg(feature = "client-retail")]
pub(super) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    for (name, function) in [
        ("SetCustomName", set_custom_name as rilua::RustFn),
        ("SetPetLoadOutInfo", set_loadout),
        ("GetPetLoadOutInfo", get_loadout),
        ("PetIsSlotted", is_slotted),
        ("SetFilterChecked", set_filter),
        ("IsFilterChecked", is_filter_checked),
        ("SetDefaultFilters", reset_filters),
        ("IsUsingDefaultFilters", uses_default_filters),
    ] {
        table_set_rust_fn_static(state, ns, name, function)?;
    }
    Ok(())
}

fn publish_list_update(state: &mut LuaState) {
    fire_named_event_state(state, "PET_JOURNAL_LIST_UPDATE", &[]);
}

fn owned_pet_mut<'a>(sim: &'a mut SimState, id: &str) -> Option<&'a mut PetData> {
    sim.world
        .pets
        .iter_mut()
        .find(|p| p.is_collected && p.pet_id == id)
}

// Blizzard_PetCollection.lua:20-32 passes the name or empty string to reset it.
#[cfg(feature = "client-retail")]
fn set_custom_name(state: &mut LuaState) -> LuaResult<u32> {
    let id = String::from_stack(state, 1)?;
    let name = String::from_stack(state, 2)?;
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let Some(pet) = owned_pet_mut(&mut sim, &id) else {
            return Ok(0);
        };
        let new_name = (!name.is_empty()).then_some(name);
        let changed = pet.custom_name != new_name;
        pet.custom_name = new_name;
        changed
    };
    if changed {
        publish_list_update(state);
    }
    Ok(0)
}

// Blizzard_PetCollection.lua:930-934 sends numeric 0/1, not Lua truthiness.
fn set_favorite(state: &mut LuaState) -> LuaResult<u32> {
    let id = String::from_stack(state, 1)?;
    let favorite = favorite_flag(state)?;
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let Some(pet) = owned_pet_mut(&mut sim, &id) else {
            return Ok(0);
        };
        let changed = pet.is_favorite != favorite;
        pet.is_favorite = favorite;
        changed
    };
    if changed {
        publish_list_update(state);
    }
    Ok(0)
}

fn favorite_flag(state: &LuaState) -> LuaResult<bool> {
    match stack_val(state, 2) {
        Val::Num(0.0) => Ok(false),
        Val::Num(1.0) => Ok(true),
        Val::Bool(value) => Ok(value),
        _ => Err(rilua::runtime_error(
            "SetFavorite expects 0, 1 or a boolean",
        )),
    }
}

fn is_favorite(state: &mut LuaState) -> LuaResult<u32> {
    let id = String::from_stack(state, 1)?;
    let favorite =
        super::find_pet_by_pet_id(state, &id).is_some_and(|p| p.is_collected && p.is_favorite);
    favorite.into_stack(state)
}

fn has_favorites(state: &mut LuaState) -> LuaResult<u32> {
    let favorite = borrow_state(state)?
        .world
        .pets
        .iter()
        .any(|p| p.is_collected && p.is_favorite);
    favorite.into_stack(state)
}

fn owned_pet(state: &LuaState, id: &str) -> Option<PetData> {
    super::find_pet_by_pet_id(state, id).filter(|p| p.is_collected)
}

// The original list item forwards its GUID into PickupPet at line 1055.
fn pickup_pet(state: &mut LuaState) -> LuaResult<u32> {
    let id = String::from_stack(state, 1)?;
    if owned_pet(state, &id).is_some() {
        cursor_model::place(state, CursorInfo::BattlePet { pet_id: id })?;
        cursor_model::legacy_changed(state);
    }
    Ok(0)
}

#[cfg(feature = "client-retail")]
fn loadout_slot(state: &LuaState) -> LuaResult<Option<usize>> {
    let slot = u32::from_stack(state, 1)? as usize;
    Ok(slot.checked_sub(1).filter(|&slot| slot < LOADOUT_SIZE))
}

// Blizzard_PetCollection.xml:571-603 consumes the cursor GUID and puts it in a one-based slot.
#[cfg(feature = "client-retail")]
fn set_loadout(state: &mut LuaState) -> LuaResult<u32> {
    let Some(slot) = loadout_slot(state)? else {
        return Ok(0);
    };
    let id = String::from_stack(state, 2)?;
    let Some(pet) = owned_pet(state, &id) else {
        return Ok(0);
    };
    if pet.quality <= 0 {
        return Ok(0);
    }
    let mut sim = borrow_state_mut(state)?;
    let loadout = &mut sim.world.pet_journal_state.loadout;
    if let Some(previous) = loadout
        .iter()
        .position(|p| p.as_ref().is_some_and(|p| p.id == id))
    {
        loadout.swap(slot, previous);
    } else {
        loadout[slot] = Some(LoadoutPet {
            id,
            abilities: super::abilities::default_loadout_abilities(pet.species_id),
        });
    }
    drop(sim);
    publish_list_update(state);
    Ok(0)
}

// PetJournalInfoDocumentation.lua:182-198 provides the five-result shape.
#[cfg(feature = "client-retail")]
fn get_loadout(state: &mut LuaState) -> LuaResult<u32> {
    let pet = {
        let sim = borrow_state(state)?;
        loadout_slot(state)?.and_then(|slot| sim.world.pet_journal_state.loadout[slot].clone())
    };
    let (id, abilities) = match pet {
        Some(pet) => (create_string(state, &pet.id), pet.abilities),
        None => (Val::Nil, [0; 3]),
    };
    state.push(id);
    for ability in abilities {
        state.push(Val::Num(f64::from(ability)));
    }
    state.push(Val::Bool(false));
    Ok(5)
}

#[cfg(feature = "client-retail")]
fn is_slotted(state: &mut LuaState) -> LuaResult<u32> {
    let id = String::from_stack(state, 1)?;
    let slotted = borrow_state(state)?
        .world
        .pet_journal_state
        .loadout
        .iter()
        .flatten()
        .any(|p| p.id == id);
    slotted.into_stack(state)
}

#[cfg(feature = "client-retail")]
fn filter_slot(state: &LuaState) -> LuaResult<Option<usize>> {
    let index = u32::from_stack(state, 1)? as usize;
    Ok(index.checked_sub(1).filter(|&index| index < 4))
}

#[cfg(feature = "client-retail")]
fn is_filter_checked(state: &mut LuaState) -> LuaResult<u32> {
    let sim = borrow_state(state)?;
    let selected = filter_slot(state)?.is_some_and(|i| sim.world.pet_journal_state.filters.0[i]);
    drop(sim);
    selected.into_stack(state)
}

#[cfg(feature = "client-retail")]
fn set_filter(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = filter_slot(state)? else {
        return Ok(0);
    };
    let selected = bool::from_stack(state, 2)?;
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let flags = &mut sim.world.pet_journal_state.filters.0;
        let changed = flags[index] != selected;
        flags[index] = selected;
        changed
    };
    if changed {
        publish_list_update(state);
    }
    Ok(0)
}

#[cfg(feature = "client-retail")]
fn reset_filters(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.world.pet_journal_state.filters = PetFilters::default();
    publish_list_update(state);
    Ok(0)
}

#[cfg(feature = "client-retail")]
fn uses_default_filters(state: &mut LuaState) -> LuaResult<u32> {
    let default = borrow_state(state)?.world.pet_journal_state.filters == PetFilters::default();
    default.into_stack(state)
}
