//! Retail stable diet, using the enUS CreatureFamily and ItemPetFood rows.

use super::food_catalog::family_foods;
use crate::c_api::helpers::set_table_array;
use crate::lua_api::methods::{borrow_state, create_string, create_table};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let ns = super::ensure_namespace(state, "C_StableInfo")?;
    table_set_rust_fn_static(state, ns, "GetStablePetFoodTypes", food_types)?;
    #[cfg(feature = "client-retail")]
    {
        let globals = state.global;
        table_set_rust_fn_static(state, globals, "GetPetFoodTypes", current_pet_food_types)?;
    }
    Ok(())
}

/// The food names of the summoned pet as separate values, and nothing without a pet.
/// VERIFIED: the name is public on Retail 12.1.5.70688. INFERRED: the results, from the same
/// function of the Classic clients (`Blizzard_CharacterFrame/Cata/PetPaperDollFrame.xml:185`).
#[cfg(feature = "client-retail")]
fn current_pet_food_types(state: &mut LuaState) -> LuaResult<u32> {
    let family = {
        let sim = borrow_state(state)?;
        let family = sim.pet.creature_family_id;
        family.and_then(crate::c_api::creature_family::by_id)
    };
    let mut count = 0;
    for food in family_foods(family.map_or("", |family| family.name)) {
        let value = create_string(state, food);
        state.push(value);
        count += 1;
    }
    Ok(count)
}

fn food_types(state: &mut LuaState) -> LuaResult<u32> {
    let slot = u32::from_stack(state, 1)?;
    let family = {
        let sim = borrow_state(state)?;
        let stable = sim.stable_pet_slots.get(&slot).and_then(Option::as_ref);
        let active = sim.stable_active_pets.iter().find(|pet| pet.slot() == slot);
        stable
            .or(active)
            .map_or_else(String::new, |pet| pet.family().to_owned())
    };
    let result = create_table(state);
    state.push(result);
    for (index, food) in family_foods(&family).enumerate() {
        let value = create_string(state, food);
        set_table_array(state, result, (index + 1) as i64, value);
    }
    Ok(1)
}
