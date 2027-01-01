use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::SimState;
use crate::lua_api::state_types::PetData;
use rilua::vm::state::LuaState;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod mutations;

pub fn displayed_pets(sim: &SimState) -> impl Iterator<Item = &PetData> {
    let pets = sim
        .world
        .pets
        .iter()
        .filter(|pet| sim.pet_journal_search.matches(&pet.name))
        .filter(|pet| matches_collection_filters(sim, pet));
    #[cfg(feature = "retail-12-1-5")]
    {
        let mut pets: Vec<_> = pets.collect();
        sort_pets(&mut pets, sim.world.pet_journal_state.sort_parameter);
        pets.into_iter()
    }
    #[cfg(not(feature = "retail-12-1-5"))]
    pets
}

#[cfg(feature = "retail-12-1-5")]
fn sort_pets(pets: &mut [&PetData], parameter: i32) {
    pets.sort_by(|a, b| match parameter {
        1 => a.name.cmp(&b.name),
        2 => b.level.cmp(&a.level),
        3 => b.quality.cmp(&a.quality),
        4 => a.pet_type.cmp(&b.pet_type),
        _ => std::cmp::Ordering::Equal,
    });
}

pub fn find_pet_by_pet_id(state: &LuaState, pet_id: &str) -> Option<PetData> {
    if pet_id.is_empty() {
        return None;
    }
    let st = borrow_state(state).ok()?;
    st.world
        .pets
        .iter()
        .find(|pet| pet.pet_id == pet_id)
        .cloned()
}

pub fn find_pet_by_species_id(state: &LuaState, species_id: u32) -> Option<PetData> {
    let st = borrow_state(state).ok()?;
    st.world
        .pets
        .iter()
        .find(|pet| pet.species_id == species_id)
        .cloned()
}

fn matches_collection_filters(sim: &SimState, pet: &PetData) -> bool {
    #[cfg(feature = "retail-12-1-5")]
    return sim.world.pet_journal_state.filters.includes(pet);
    #[cfg(feature = "client-wowforever")]
    return sim.world.forever_pet_filters.includes(pet);
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    {
        let _ = (sim, pet);
        true
    }
}

// Existing simulator stat projection; shared by GetPetStats and companion links.
const BASE_PET_HEALTH: i32 = 100;
const PET_HEALTH_PER_LEVEL: i32 = 20;
const PET_HEALTH_PER_RARITY: i32 = 10;
const BASE_PET_ATTACK: i32 = 10;
const PET_ATTACK_PER_LEVEL: i32 = 2;
const BASE_PET_SPEED: i32 = 10;

pub fn pet_stats(pet: &PetData) -> (i32, i32, i32, i32) {
    let level = pet.level.max(1);
    let rarity = pet.quality.max(1);
    let max_health =
        BASE_PET_HEALTH + (level * PET_HEALTH_PER_LEVEL) + (rarity * PET_HEALTH_PER_RARITY);
    let attack = BASE_PET_ATTACK + (level * PET_ATTACK_PER_LEVEL) + rarity;
    let speed = BASE_PET_SPEED + level + rarity;
    (max_health, attack, speed, rarity)
}
