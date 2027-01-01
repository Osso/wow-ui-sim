//! C_PetJournal namespace.

use crate::c_api::c_pet_journal::displayed_pets;
use crate::c_api::c_pet_journal::find_pet_by_pet_id;
use crate::c_api::c_pet_journal::find_pet_by_species_id;
use crate::c_api::c_pet_journal::pet_stats;
use crate::lua_api::methods::{borrow_state, create_string, val_to_string};
use crate::lua_api::state_types::PetData;
use crate::lua_bridge::{FromStack, IntoStack, TableBuilder, stack_val};
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;

const DEFAULT_PET_CARD_MODEL_SCENE_ID: i32 = 596;
const DEFAULT_PET_LOADOUT_MODEL_SCENE_ID: i32 = 596;

fn pet_get_num_pets(state: &mut LuaState) -> LuaResult<u32> {
    let st = borrow_state(state)?;
    let total = displayed_pets(&st).count() as i32;
    let owned = st.world.pets.iter().filter(|p| p.is_collected).count() as i32;
    drop(st);
    (total, owned).into_stack(state)
}

fn pet_get_num_pet_types(state: &mut LuaState) -> LuaResult<u32> {
    (10i32).into_stack(state)
}

/// VERIFIED on Retail and Mists (answer 656, Q14): a fixed number.
fn pet_get_num_pet_sources(state: &mut LuaState) -> LuaResult<u32> {
    (12i32).into_stack(state)
}

fn pet_get_num_collected_info(state: &mut LuaState) -> LuaResult<u32> {
    let _ = i32::from_stack(state, 1)?;
    let st = borrow_state(state)?;
    let total = st.world.pets.len() as i32;
    let collected = st.world.pets.iter().filter(|pet| pet.is_collected).count() as i32;
    drop(st);
    (collected, total).into_stack(state)
}

pub fn push_species_name_icon_type(state: &mut LuaState, pet: &PetData) {
    let name = create_string(state, &pet.name);
    state.push(name);
    state.push(Val::Num(pet.icon as f64));
    state.push(Val::Num(f64::from(pet.pet_type_index())));
}

pub fn find_pet_by_index(state: &LuaState, index: i32) -> Option<PetData> {
    let st = borrow_state(state).ok()?;
    let pet_index = usize::try_from(index.checked_sub(1)?).ok()?;
    displayed_pets(&st).nth(pet_index).cloned()
}

pub fn pet_index_from_stack(state: &mut LuaState, stack_index: i32) -> Option<i32> {
    let value = stack_val(state, stack_index);
    match value {
        Val::Num(index) => Some(index as i32),
        Val::Str(_) => val_to_string(state, value)?.parse::<i32>().ok(),
        _ => None,
    }
}

pub fn find_forever_pet_by_id(state: &LuaState) -> Option<PetData> {
    let value = stack_val(state, 1);
    let pet_id = val_to_string(state, value)?;
    find_pet_by_pet_id(state, &pet_id)
}

pub fn pet_get_model_scene_info_by_species_id(state: &mut LuaState) -> LuaResult<u32> {
    let species_id = u32::from_stack(state, 1)?;
    if find_pet_by_species_id(state, species_id).is_none() {
        return Ok(0);
    }

    (
        DEFAULT_PET_CARD_MODEL_SCENE_ID,
        DEFAULT_PET_LOADOUT_MODEL_SCENE_ID,
    )
        .into_stack(state)
}

fn find_pet_by_stack_arg(state: &LuaState, index: i32) -> Option<PetData> {
    match stack_val(state, index) {
        Val::Str(value) => {
            let pet_id = val_to_string(state, Val::Str(value))?;
            let species_id = pet_id.parse::<u32>().ok();
            find_pet_by_pet_id(state, &pet_id).or_else(|| {
                species_id.and_then(|species_id| find_pet_by_species_id(state, species_id))
            })
        }
        Val::Num(species_id) => find_pet_by_species_id(state, species_id as u32),
        _ => None,
    }
}

fn pet_get_stats(state: &mut LuaState) -> LuaResult<u32> {
    let Some(pet) = find_pet_by_stack_arg(state, 1) else {
        return Ok(0);
    };

    let (max_health, attack, speed, rarity) = pet_stats(&pet);
    state.push(Val::Num(max_health as f64));
    state.push(Val::Num(max_health as f64));
    state.push(Val::Num(attack as f64));
    state.push(Val::Num(speed as f64));
    state.push(Val::Num(rarity as f64));
    Ok(5)
}

pub fn register_pet_fanfare_stubs(tb: TableBuilder) -> LuaResult<TableBuilder> {
    tb.set_function("ClearRecentFanfares", |_state| Ok(0))?
        .set_function("ClearFanfare", |_state| Ok(0))?
        .set_function("PetNeedsFanfare", |state| false.into_stack(state))?
        .set_function("GetNumPetsNeedingFanfare", |state| (0i32).into_stack(state))
}

pub fn register_pet_default_filter_stubs(tb: TableBuilder) -> LuaResult<TableBuilder> {
    tb.set_function("IsUsingDefaultFilters", |state| true.into_stack(state))?
        .set_function("SetDefaultFilters", |_state| Ok(0))
}

pub fn register_pet_type_source_filter_stubs(tb: TableBuilder) -> LuaResult<TableBuilder> {
    tb.set_function("IsPetTypeChecked", |state| false.into_stack(state))?
        .set_function("IsPetSourceChecked", |state| false.into_stack(state))?
        .set_function("SetPetTypeFilter", |_state| Ok(0))?
        .set_function("SetPetSourceChecked", |_state| Ok(0))?
        .set_function("SetAllPetTypesChecked", |_state| Ok(0))?
        .set_function("SetAllPetSourcesChecked", |_state| Ok(0))
}

pub fn register_pet_count_stubs(tb: TableBuilder) -> LuaResult<TableBuilder> {
    tb.set_function("GetNumPets", pet_get_num_pets)?
        .set_function("GetNumPetTypes", pet_get_num_pet_types)?
        .set_function("GetNumPetSources", pet_get_num_pet_sources)?
        .set_function("GetNumCollectedInfo", pet_get_num_collected_info)
}

pub fn register_pet_loadout_stubs(tb: TableBuilder) -> LuaResult<TableBuilder> {
    tb.set_function("GetPetCooldownByGUID", |state| {
        (0.0f64, 0.0f64, false).into_stack(state)
    })?
    .set_function("GetPetLoadOutInfo", pet_get_loadout_info)?
    .set_function("GetPetStats", pet_get_stats)?
    .set_function("GetPetSortParameter", |state| {
        state.push(Val::Num(0.0));
        Ok(1)
    })?
    .set_function("SetPetSortParameter", |_state| Ok(0))
}

fn pet_get_loadout_info(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Nil);
    state.push(Val::Num(0.0));
    state.push(Val::Num(0.0));
    state.push(Val::Num(0.0));
    // Forever cannot open a slot (`register_locked_loadout`).
    state.push(Val::Bool(cfg!(feature = "client-wowforever")));
    Ok(5)
}

pub fn register_pet_summon_stubs(tb: TableBuilder) -> LuaResult<TableBuilder> {
    tb.set_function("GetPetSummonInfo", |state| {
        state.push(Val::Nil);
        Ok(1)
    })?
    .set_function("GetSummonedPetGUID", |_state| Ok(0))?
    .set_function("GetSummonBattlePetCooldown", |state| {
        (0.0f64, 0.0f64, false).into_stack(state)
    })?
    .set_function("SummonPetByGUID", |_state| Ok(0))?
    .set_function("SummonRandomPet", |_state| Ok(0))?
    .set_function("SpellTargetBattlePet", |_state| Ok(0))
}

pub fn register_pet_journal_state_stubs(tb: TableBuilder) -> LuaResult<TableBuilder> {
    tb.set_function("HasFavoritePets", |state| false.into_stack(state))?
        .set_function("IsFindBattleEnabled", |state| false.into_stack(state))?
        .set_function("IsJournalUnlocked", |state| true.into_stack(state))
}

pub fn register_pet_mutation_stubs(tb: TableBuilder) -> LuaResult<TableBuilder> {
    tb.set_function("SetCustomName", |_state| Ok(0))?
        .set_function("SetFavorite", |_state| Ok(0))?
        .set_function("PickupPet", |_state| Ok(0))?
        .set_function("PickupSummonRandomPet", |_state| Ok(0))?
        .set_function("ReleasePetByID", |_state| Ok(0))?
        .set_function("CagePetByID", |_state| Ok(0))
}

pub fn register_pet_predicate_stubs(tb: TableBuilder) -> LuaResult<TableBuilder> {
    tb.set_function("PetIsFavorite", |state| false.into_stack(state))?
        .set_function("PetIsHurt", |state| false.into_stack(state))?
        .set_function("PetIsLockedForConvert", |state| false.into_stack(state))?
        .set_function("PetIsRevoked", |state| false.into_stack(state))?
        .set_function("PetIsSlotted", |state| false.into_stack(state))?
        .set_function("PetIsSummonable", |state| false.into_stack(state))?
        .set_function("PetIsTradable", |state| false.into_stack(state))
}
