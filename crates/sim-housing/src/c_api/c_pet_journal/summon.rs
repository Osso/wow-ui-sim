//! Pinned PetJournalInfoDocumentation.lua and Classic/Blizzard_PetCollection.lua
//! (R88h132). INFERRED: supplied ownership permits the local summon; additional
//! native restrictions are unknown.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::real::math_extensions::random_index;
use crate::lua_api::globals::real::protected_globals::refused_inside;
#[cfg(modern_retail_api)]
use crate::lua_api::globals::real::stdlib_arguments::text_argument;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};
#[cfg(modern_retail_api)]
use sim_base::lua_api::globals::real::usage_errors::usage_error;

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    // VERIFIED: Forever Shared/SlashCommands.lua:1682 calls this API.
    table_set_rust_fn_static(state, namespace, "FindPetIDByName", find_pet_id_by_name)?;
    table_set_rust_fn_static(state, namespace, "PetIsSummonable", is_summonable)?;
    table_set_rust_fn_static(state, namespace, "GetSummonedPetGUID", summoned_guid)?;
    table_set_rust_fn_static(state, namespace, "SummonPetByGUID", summon_pet)?;
    // VERIFIED: Forever Shared/SlashCommands.lua:1698,1709 pass false/true.
    table_set_rust_fn_static(state, namespace, "SummonRandomPet", summon_random_pet)?;
    if ACTIVE.uses_retail_model() {
        table_set_rust_fn_static(state, namespace, "PickupSummonRandomPet", pickup_random_pet)?;
    }
    if ACTIVE.shares_retail_12_api() {
        table_set_rust_fn_static(
            state,
            namespace,
            "GetSummonRandomFavoritePetGUID",
            random_favorite_guid,
        )?;
    }
    #[cfg(modern_retail_api)]
    register_old_queries(state, namespace)?;
    table_set_rust_fn_static(state, namespace, "DismissSummonedPet", dismiss_pet)
}

/// No stock file calls these (clean-room answer 651i).
#[cfg(modern_retail_api)]
fn register_old_queries(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    // INFERRED: the journal is writable, as `IsJournalUnlocked` says.
    let read_only = crate::c_api::helpers::push_false::<()>;
    table_set_rust_fn_static(state, namespace, "IsJournalReadOnly", read_only)?;
    table_set_rust_fn_static(state, namespace, "PetIsCapturable", is_capturable)?;
    table_set_rust_fn_static(state, namespace, "PetIsUsable", is_usable)?;
    let globals = state.global;
    table_set_rust_fn_static(state, globals, "SummonRandomCritter", summon_random_critter)
}

/// The usage texts are those of the client.
#[cfg(modern_retail_api)]
fn required_guid(state: &LuaState, usage: &str) -> LuaResult<String> {
    text_argument(state, 1).ok_or_else(|| usage_error(state, 1, usage))
}

/// INFERRED: false, because the journal knows no wild pet that the player could capture.
#[cfg(modern_retail_api)]
fn is_capturable(state: &mut LuaState) -> LuaResult<u32> {
    required_guid(state, "Usage: PetIsCaptureable(petGUID)")?;
    state.push(Val::Bool(false));
    Ok(1)
}

/// INFERRED: an owned pet is usable. VERIFIED: false for an unknown GUID.
#[cfg(modern_retail_api)]
fn is_usable(state: &mut LuaState) -> LuaResult<u32> {
    let guid = required_guid(state, "Usage: PetIsUsable(ID)")?;
    let usable = owns_pet(state, &guid);
    state.push(Val::Bool(usable));
    Ok(1)
}

/// The client ignores the arguments and picks from all pets. Its result value is UNKNOWN.
#[cfg(modern_retail_api)]
fn summon_random_critter(state: &mut LuaState) -> LuaResult<u32> {
    summon_random_owned_pet(state, false, "SummonRandomCritter")
}

// R88h175 (Retail 70688): first matching owned entry, followed by the catalog.
// INFERRED: use that same lookup for the Forever slash consumer.
fn find_pet_id_by_name(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let matched = {
        let sim = borrow_state(state)?;
        match_pet_name(&sim.world.pets, &name)
    };
    let Some((species, guid)) = matched else {
        return Ok(0);
    };
    state.push(Val::Num(f64::from(species)));
    let value = guid
        .as_deref()
        .map_or(Val::Nil, |guid| create_string(state, guid));
    state.push(value);
    Ok(2)
}

fn match_pet_name(
    pets: &[crate::lua_api::state_types::PetData],
    name: &str,
) -> Option<(u32, Option<String>)> {
    let owned = pets.iter().filter(|pet| pet.is_collected).find(|pet| {
        pet.custom_name
            .as_deref()
            .is_some_and(|custom| custom.eq_ignore_ascii_case(name))
            || pet.name.eq_ignore_ascii_case(name)
    });
    if let Some(pet) = owned {
        return Some((pet.species_id, Some(pet.pet_id.clone())));
    }
    pets.iter()
        .find(|pet| pet.name.eq_ignore_ascii_case(name))
        .map(|pet| (pet.species_id, None))
}

fn owns_pet(state: &LuaState, guid: &str) -> bool {
    super::find_pet_by_pet_id(state, guid).is_some_and(|pet| pet.is_collected)
}

fn is_summonable(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    let available = owns_pet(state, &guid);
    state.push(Val::Bool(available));
    Ok(1)
}

fn summoned_guid(state: &mut LuaState) -> LuaResult<u32> {
    let guid = borrow_state(state)?.pet.summoned_battle_pet_guid.clone();
    let value = guid
        .as_deref()
        .map_or(Val::Nil, |guid| create_string(state, guid));
    state.push(value);
    Ok(1)
}

fn summon_pet(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    if refused_inside(state, "C_PetJournal.SummonPetByGUID")? {
        return Ok(0);
    }
    // INFERRED R88h231: the Retail and Mists journal (Shared/Blizzard_PetCollection.lua)
    // and dismiss slash command repeat the active GUID.
    let toggle_active = ACTIVE.uses_retail_model() || ACTIVE == ClientProfile::Mists;
    request_owned_pet(state, guid, toggle_active)?;
    Ok(0)
}

pub(super) fn request_owned_pet(
    state: &mut LuaState,
    guid: String,
    toggle_active: bool,
) -> LuaResult<bool> {
    if !owns_pet(state, &guid) {
        return Ok(false);
    }
    let dismiss = toggle_active
        && borrow_state(state)?.pet.summoned_battle_pet_guid.as_deref() == Some(guid.as_str());
    change_pet(state, if dismiss { None } else { Some(guid) })?;
    Ok(true)
}

fn summon_random_pet(state: &mut LuaState) -> LuaResult<u32> {
    let favorites = Option::<bool>::from_stack(state, 1)?.unwrap_or(false);
    summon_random_owned_pet(state, favorites, "C_PetJournal.SummonRandomPet")
}

fn summon_random_owned_pet(
    state: &mut LuaState,
    favorites: bool,
    function: &str,
) -> LuaResult<u32> {
    let candidates: Vec<_> = borrow_state(state)?
        .world
        .pets
        .iter()
        .filter(|pet| pet.is_collected && (!favorites || pet.is_favorite))
        .map(|pet| pet.pet_id.clone())
        .collect();
    if let Some(guid) = choose_random_pet(state, &candidates)?
        && !refused_inside(state, function)?
    {
        change_pet(state, Some(guid))?;
    }
    Ok(0)
}

fn choose_random_pet(state: &mut LuaState, candidates: &[String]) -> LuaResult<Option<String>> {
    let index = random_index(state, candidates.len())?;
    Ok(index.and_then(|index| candidates.get(index)).cloned())
}

fn pickup_random_pet(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::globals::real::cursor_model;
    use crate::lua_api::state::CursorInfo;
    // VERIFIED spell ID: Blizzard_PetCollection.xml:845. Native tuple UNKNOWN.
    const RANDOM_PET_SPELL: u32 = 243819;
    if borrow_state(state)?
        .world
        .pets
        .iter()
        .any(|pet| pet.is_collected)
    {
        cursor_model::place(
            state,
            CursorInfo::Spell {
                spell_id: RANDOM_PET_SPELL,
            },
        )?;
    }
    Ok(0)
}

fn dismiss_pet(state: &mut LuaState) -> LuaResult<u32> {
    let guid = Option::<String>::from_stack(state, 1)?;
    let active = borrow_state(state)?.pet.summoned_battle_pet_guid.clone();
    if guid.is_none() || guid == active {
        change_pet(state, None)?;
    }
    Ok(0)
}

fn change_pet(state: &mut LuaState, next: Option<String>) -> LuaResult<()> {
    {
        let mut sim = borrow_state_mut(state)?;
        let active = &mut sim.pet.summoned_battle_pet_guid;
        if *active == next {
            return Ok(());
        }
        *active = next;
    }
    let companion_type = create_string(state, "CRITTER");
    dispatch_event_now(state, "COMPANION_UPDATE", &[companion_type])
}

// INFERRED from the existing favorite-only random summon model. This query
// selects without changing the active companion (publication CSV line 3056).
fn random_favorite_guid(state: &mut LuaState) -> LuaResult<u32> {
    let favorites: Vec<_> = borrow_state(state)?
        .world
        .pets
        .iter()
        .filter(|pet| pet.is_collected && pet.is_favorite)
        .map(|pet| pet.pet_id.clone())
        .collect();
    let guid = choose_random_pet(state, &favorites)?;
    let value = guid
        .as_deref()
        .map_or(Val::Nil, |guid| create_string(state, guid));
    state.push(value);
    Ok(1)
}
