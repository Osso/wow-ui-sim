use crate::c_api::c_stable_info::food_catalog::family_foods;
#[cfg(classic_client_api)]
use crate::client_profile::ACTIVE;
#[cfg(classic_client_api)]
use rilua::LuaApiMut;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_combat::lua_api::globals::real::classic_pet_stable::CURRENT_PET;
#[cfg(any(classic_client_api, feature = "client-wrath"))]
pub(crate) use sim_combat::lua_api::globals::real::classic_pet_stable::buy_stable_slot;
#[cfg(not(classic_client_api))]
#[cfg(any(classic_client_api, feature = "client-wrath"))]
pub(crate) use sim_combat::lua_api::globals::real::classic_pet_stable::click_stable_pet;
#[cfg(classic_client_api)]
pub(crate) use sim_combat::lua_api::globals::real::classic_pet_stable::click_stable_pet;
#[cfg(any(classic_client_api, feature = "client-wrath"))]
pub(crate) use sim_combat::lua_api::globals::real::classic_pet_stable::get_next_stable_slot_cost;
#[cfg(feature = "client-wrath")]
pub(crate) use sim_combat::lua_api::globals::real::classic_pet_stable::get_num_stable_pets;
#[cfg(any(classic_client_api, feature = "client-wrath"))]
pub(crate) use sim_combat::lua_api::globals::real::classic_pet_stable::get_num_stable_slots;
#[cfg(any(classic_client_api, feature = "client-wrath"))]
pub(crate) use sim_combat::lua_api::globals::real::classic_pet_stable::get_selected_stable_pet;
#[cfg(any(classic_client_api, feature = "client-wrath"))]
pub(crate) use sim_combat::lua_api::globals::real::classic_pet_stable::get_stable_pet_info;
pub(crate) use sim_combat::lua_api::globals::real::classic_pet_stable::pet_in;
#[cfg(any(classic_client_api, feature = "client-wrath"))]
pub(crate) use sim_combat::lua_api::globals::real::classic_pet_stable::pickup_stable_pet;
pub(crate) use sim_combat::lua_api::globals::real::classic_pet_stable::push_text;
use sim_combat::lua_api::globals::real::classic_pet_stable::read_slot;
pub(crate) use sim_combat::lua_api::globals::real::classic_pet_stable::register_admin;
#[cfg(classic_client_api)]
use sim_combat::lua_api::globals::real::classic_pet_stable::register_mists;
#[cfg(classic_client_api)]
use sim_combat::lua_api::globals::real::classic_pet_stable::register_vanilla;
#[cfg(any(classic_client_api, feature = "client-wrath"))]
pub(crate) use sim_combat::lua_api::globals::real::classic_pet_stable::set_pet_stable_paperdoll;

#[cfg(classic_client_api)]
pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    let globals: [(&str, rilua::RustFn); 10] = [
        ("GetStablePetInfo", get_stable_pet_info),
        ("GetStablePetFoodTypes", get_stable_pet_food_types),
        ("PickupStablePet", pickup_stable_pet),
        ("ClickStablePet", click_stable_pet),
        ("GetSelectedStablePet", get_selected_stable_pet),
        ("GetNumStableSlots", get_num_stable_slots),
        ("GetNextStableSlotCost", get_next_stable_slot_cost),
        ("BuyStableSlot", buy_stable_slot),
        ("SetPetStablePaperdoll", set_pet_stable_paperdoll),
        // Mists calls it from the pet page (`Cata/PetPaperDollFrame.xml:185`).
        ("GetPetFoodTypes", get_pet_food_types),
    ];
    for (name, function) in globals {
        LuaApiMut::register_function(lua, name, function)?;
    }
    if ACTIVE.is_vanilla_client() {
        register_vanilla(lua)
    } else {
        register_mists(lua)
    }
}

fn push_foods(state: &mut LuaState, slot: u32) -> LuaResult<u32> {
    let Some(pet) = pet_in(state, slot)? else {
        return Ok(0);
    };
    let mut count = 0;
    for food in family_foods(pet.text_field("familyName")) {
        push_text(state, food);
        count += 1;
    }
    Ok(count)
}

pub(crate) fn get_stable_pet_food_types(state: &mut LuaState) -> LuaResult<u32> {
    let slot = read_slot(state, "GetStablePetFoodTypes")?;
    push_foods(state, slot)
}

pub(crate) fn get_pet_food_types(state: &mut LuaState) -> LuaResult<u32> {
    push_foods(state, CURRENT_PET)
}
