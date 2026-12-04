//! Retail stable diet, using the enUS CreatureFamily and ItemPetFood rows.

use crate::c_api::helpers::set_table_array;
use crate::lua_api::methods::{borrow_state, create_string, create_table};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::LuaResult;
use rilua::vm::state::LuaState;

mod catalog;

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let ns = super::ensure_namespace(state, "C_StableInfo")?;
    table_set_rust_fn_static(state, ns, "GetStablePetFoodTypes", food_types)
}

fn food_types(state: &mut LuaState) -> LuaResult<u32> {
    let slot = u32::from_stack(state, 1)?;
    let mask = {
        let sim = borrow_state(state)?;
        let stable = sim.stable_pet_slots.get(&slot).and_then(Option::as_ref);
        let active = sim
            .stable_active_pets
            .iter()
            .flatten()
            .find(|pet| pet.slot() == slot);
        stable
            .or(active)
            .map_or(0, |pet| family_food_mask(pet.family()))
    };
    let result = create_table(state);
    state.push(result);
    for (index, food) in foods_in_mask(mask).enumerate() {
        let value = create_string(state, food);
        set_table_array(state, result, (index + 1) as i64, value);
    }
    Ok(1)
}

fn family_food_mask(family: &str) -> u16 {
    catalog::FAMILIES
        .binary_search_by_key(&family, |(name, _)| *name)
        .ok()
        .map_or(0, |index| catalog::FAMILIES[index].1)
}

fn foods_in_mask(mask: u16) -> impl Iterator<Item = &'static str> {
    // VERIFIED R88h171: the builder tests the mask at food ID minus one.
    catalog::FOODS
        .iter()
        .filter_map(move |&(id, name)| (mask & (1 << (id - 1)) != 0).then_some(name))
}
