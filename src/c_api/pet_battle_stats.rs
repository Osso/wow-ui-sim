//! The `C_PetBattles` stats of a pet, for every client but Wrath. They read the pets of `SimState.pet_battles`.
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::PetBattlePet;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let ns = super::ensure_namespace(state, "C_PetBattles")?;
    table_set_rust_fn_static(state, ns, "GetHealth", get_health)?;
    table_set_rust_fn_static(state, ns, "GetMaxHealth", get_max_health)?;
    table_set_rust_fn_static(state, ns, "GetPower", get_power)?;
    table_set_rust_fn_static(state, ns, "GetSpeed", get_speed)?;
    table_set_rust_fn_static(state, ns, "GetLevel", get_level)?;
    table_set_rust_fn_static(state, ns, "GetXP", get_xp)?;
    table_set_rust_fn_static(state, ns, "GetActivePet", get_active_pet)
}

pub(super) fn pet_key(state: &mut LuaState) -> LuaResult<(i32, i32)> {
    Ok((i32::from_stack(state, 1)?, i32::from_stack(state, 2)?))
}

pub(super) fn pet_at(state: &LuaState, owner: i32, slot: i32) -> LuaResult<Option<PetBattlePet>> {
    let index = slot
        .checked_sub(1)
        .and_then(|index| usize::try_from(index).ok());
    let sim = borrow_state(state)?;
    let pets = match owner {
        1 => Some(&sim.pet_battles.player_pets),
        2 => Some(&sim.pet_battles.enemy_pets),
        _ => None,
    };
    Ok(pets
        .and_then(|pets| index.and_then(|index| pets.get(index)))
        .cloned())
}

fn push_pet_stat(
    state: &mut LuaState,
    absent: i32,
    field: fn(&PetBattlePet) -> i32,
) -> LuaResult<u32> {
    let (owner, slot) = pet_key(state)?;
    let value = pet_at(state, owner, slot)?.as_ref().map_or(absent, field);
    state.push(Val::Num(f64::from(value)));
    Ok(1)
}

fn get_health(state: &mut LuaState) -> LuaResult<u32> {
    // VERIFIED bounded R88f.D.54 push: absent pet => 100; complete native tail UNKNOWN.
    push_pet_stat(state, 100, |pet| pet.current_health)
}

fn get_max_health(state: &mut LuaState) -> LuaResult<u32> {
    // VERIFIED bounded R88f.D.55 push: absent pet => 100; complete native tail UNKNOWN.
    push_pet_stat(state, 100, |pet| pet.max_health)
}

fn get_power(state: &mut LuaState) -> LuaResult<u32> {
    // INFERRED nominal R88f.D.56 projection, not complete native parity.
    push_pet_stat(state, 0, |pet| pet.power)
}

fn get_speed(state: &mut LuaState) -> LuaResult<u32> {
    // INFERRED nominal R88f.D.57 projection, not complete native parity.
    push_pet_stat(state, 0, |pet| pet.speed)
}

fn get_level(state: &mut LuaState) -> LuaResult<u32> {
    // VERIFIED bounded R88f.D.58 absent-pet push is 1; complete native tail UNKNOWN.
    push_pet_stat(state, 1, |pet| pet.level)
}

fn get_xp(state: &mut LuaState) -> LuaResult<u32> {
    let (owner, slot) = pet_key(state)?;
    let (xp, max_xp) = pet_at(state, owner, slot)?.map_or((0, 0), |pet| (pet.xp, pet.max_xp));
    state.push(Val::Num(f64::from(xp)));
    state.push(Val::Num(f64::from(max_xp)));
    Ok(2)
}

fn get_active_pet(state: &mut LuaState) -> LuaResult<u32> {
    let owner = i32::from_stack(state, 1)?;
    let slot = {
        let sim = borrow_state(state)?;
        match owner {
            1 => sim.pet_battles.active_pet_player,
            2 => sim.pet_battles.active_pet_enemy,
            _ => 1,
        }
    };
    state.push(Val::Num(f64::from(slot)));
    Ok(1)
}
