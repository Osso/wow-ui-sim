//! Forever Gamepad views share existing player/pet storage without aliasing.
//!
//! Player slots 4096–4179 reserve three pages of 28 bindable positions in the
//! existing action maps. This simulator allocation is not native numbering;
//! see docs/specs/forever-gamepad-player-storage.md.

use crate::lua_api::state::FIRST_PET_ACTION_SLOT;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const FIRST_PLAYER_ACTION_SLOT: i32 = 4096;
// INFERRED from the existing simulator allocation and the documented 8-button bar.
const PLAYER_ACTION_SLOT_COUNT: i32 = 84;
const POSSESS_ACTION_SLOT_COUNT: i32 = 8;

pub(super) fn is_player_storage_slot(slot: u32) -> bool {
    (FIRST_PLAYER_ACTION_SLOT as u32..(FIRST_PLAYER_ACTION_SLOT + PLAYER_ACTION_SLOT_COUNT) as u32)
        .contains(&slot)
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let table = super::helpers::ensure_namespace(state, "C_GamepadUI")?;
    table_set_rust_fn_static(
        state,
        table,
        "GetFirstGamepadActionStorageSlotIndex",
        first_player_slot,
    )?;
    table_set_rust_fn_static(
        state,
        table,
        "GetFirstGamepadPetActionStorageSlotIndex",
        first_pet_slot,
    )?;
    table_set_rust_fn_static(
        state,
        table,
        "GetFirstGamepadActionBarStorageSlotIndexForActiveStance",
        first_stance_slot,
    )?;
    register_validators(state, table)
}

fn first_stance_slot(state: &mut LuaState) -> LuaResult<u32> {
    let sim = crate::lua_api::methods::borrow_state(state)?;
    let slot = sim
        .has_bonus_action_bar
        .then(|| sim.gamepad_stance_slots.get(&sim.bonus_bar_index).copied())
        .flatten();
    drop(sim);
    state.push(slot.map_or(Val::Nil, |slot| Val::Num(f64::from(slot))));
    Ok(1)
}

pub(crate) fn register_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    builder.set_function("SetGamepadStanceStorage", set_stance_storage)
}

fn set_stance_storage(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let bar = i32::from_stack(state, 1)?;
    let slot = i32::from_stack(state, 2)?;
    if bar <= 0 || slot <= 0 {
        return Err(rilua::runtime_error("positive bar and slot required"));
    }
    crate::lua_api::methods::borrow_state_mut(state)?
        .gamepad_stance_slots
        .insert(bar, slot);
    Ok(0)
}

// Forever GamepadUIDocumentation.lua:38-66.
fn register_validators(
    state: &mut LuaState,
    table: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        table,
        "IsValidGamepadActionStorageSlotIndex",
        validate_player_slot,
    )?;
    table_set_rust_fn_static(
        state,
        table,
        "IsValidGamepadPossessBarStorageSlotIndex",
        validate_possess_slot,
    )
}

fn validate_player_slot(state: &mut LuaState) -> LuaResult<u32> {
    validate_slot(state, FIRST_PLAYER_ACTION_SLOT, PLAYER_ACTION_SLOT_COUNT)
}

fn validate_possess_slot(state: &mut LuaState) -> LuaResult<u32> {
    validate_slot(state, FIRST_PET_ACTION_SLOT, POSSESS_ACTION_SLOT_COUNT)
}

fn validate_slot(state: &mut LuaState, first: i32, count: i32) -> LuaResult<u32> {
    let value =
        rilua::table_security::unwrap_secret(state, crate::lua_bridge::stack_val(state, 1))?;
    let Val::Num(slot) = value else {
        return Err(rilua::runtime_error(
            "gamepad storage slot must be a number",
        ));
    };
    let range = f64::from(first)..f64::from(first + count);
    state.push(Val::Bool(slot.fract() == 0.0 && range.contains(&slot)));
    Ok(1)
}

fn first_player_slot(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(FIRST_PLAYER_ACTION_SLOT as f64));
    Ok(1)
}

fn first_pet_slot(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(FIRST_PET_ACTION_SLOT as f64));
    Ok(1)
}
