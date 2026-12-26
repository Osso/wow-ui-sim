//! INFERRED Forever 70707 summoned-pet presentation and commands.
#[cfg(ptr_forever_api)]
use crate::lua_api::methods::{
    borrow_state, create_string, create_table_with_capacity, table_set_num,
};
#[cfg(ptr_forever_api)]
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
#[cfg(ptr_forever_api)]
use rilua::vm::state::LuaState;
#[cfg(ptr_forever_api)]
use rilua::{LuaResult, Val};
use std::collections::BTreeSet;

#[derive(Debug, Clone, Default)]
pub struct PetPresentation {
    pub food_types: Vec<String>,
    pub edible_items: BTreeSet<u32>,
    pub talent_tree: Option<String>,
    pub total_training_points: i32,
    pub used_training_points: i32,
    /// Zero denotes no supplied model scene.
    pub model_scene_id: u32,
}

#[cfg(ptr_forever_api)]
pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let ns = super::ensure_namespace(state, "C_PetInfo")?;
    // PetInfoDocumentation.lua:11,26,36,48,57,82,93,150.
    for (name, callback) in [
        ("CanPetEatItem", can_eat as rilua::vm::closure::RustFn),
        ("GetPetFoodTypes", food_types),
        ("GetPetHappiness", happiness),
        ("GetPetLoyalty", loyalty),
        ("GetPetTrainingPoints", training_points),
        ("GetPetUIModelSceneID", scene),
        ("PetAssistMode", super::c_pet_talent_tree::pet_assist_mode),
    ] {
        table_set_rust_fn_static(state, ns, name, callback)?;
    }
    // PTR reads the pet family: `c_pet_talent_tree`.
    #[cfg(feature = "client-wowforever")]
    table_set_rust_fn_static(state, ns, "GetPetTalentTree", talent_tree)?;
    Ok(())
}

#[cfg(ptr_forever_api)]
fn can_eat(state: &mut LuaState) -> LuaResult<u32> {
    let item = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let Val::Num(item) = item else {
        return Err(rilua::runtime_error("CanPetEatItem: expected itemID"));
    };
    let sim = borrow_state(state)?;
    let can_eat = item.fract() == 0.0
        && item > 0.0
        && item <= f64::from(u32::MAX)
        && sim.pet.icon.is_some()
        && sim.pet.forever.edible_items.contains(&(item as u32));
    drop(sim);
    state.push(Val::Bool(can_eat));
    Ok(1)
}

#[cfg(ptr_forever_api)]
fn food_types(state: &mut LuaState) -> LuaResult<u32> {
    let food = borrow_state(state)?.pet.forever.food_types.clone();
    let Val::Table(table) = create_table_with_capacity(state, food.len()) else {
        unreachable!("table constructor")
    };
    state.push(Val::Table(table));
    for (index, name) in food.iter().enumerate() {
        let name = create_string(state, name);
        table_set_num(state, table, (index + 1) as f64, name);
    }
    Ok(1)
}

#[cfg(ptr_forever_api)]
fn happiness(state: &mut LuaState) -> LuaResult<u32> {
    let values = {
        let sim = borrow_state(state)?;
        (
            sim.pet.happiness,
            sim.pet.damage_percent,
            sim.pet.loyalty_rate,
        )
    };
    if values.0 == 0 {
        return Ok(0);
    }
    state.push(Val::Num(f64::from(values.0)));
    state.push(Val::Num(f64::from(values.1)));
    state.push(Val::Num(f64::from(values.2)));
    Ok(3)
}

#[cfg(ptr_forever_api)]
fn loyalty(state: &mut LuaState) -> LuaResult<u32> {
    let name = borrow_state(state)?.pet.loyalty_label.clone();
    if name.is_empty() {
        return Ok(0);
    }
    let value = create_string(state, &name);
    state.push(value);
    Ok(1)
}

#[cfg(feature = "client-wowforever")]
fn talent_tree(state: &mut LuaState) -> LuaResult<u32> {
    let Some(name) = borrow_state(state)?.pet.forever.talent_tree.clone() else {
        return Ok(0);
    };
    let name = create_string(state, &name);
    state.push(name);
    Ok(1)
}

#[cfg(ptr_forever_api)]
fn training_points(state: &mut LuaState) -> LuaResult<u32> {
    let (total, used) = {
        let sim = borrow_state(state)?;
        (
            sim.pet.forever.total_training_points,
            sim.pet.forever.used_training_points,
        )
    };
    state.push(Val::Num(f64::from(total)));
    state.push(Val::Num(f64::from(used)));
    Ok(2)
}

#[cfg(ptr_forever_api)]
fn scene(state: &mut LuaState) -> LuaResult<u32> {
    let scene = borrow_state(state)?.pet.forever.model_scene_id;
    state.push(Val::Num(f64::from(scene)));
    Ok(1)
}
