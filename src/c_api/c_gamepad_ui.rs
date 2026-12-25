//! The gamepad action storage of PTR and Forever: ranges of the player and pet action maps.
//! The numbers are VERIFIED (clean room answers 235 and 236).
//! See `docs/specs/forever-gamepad-player-storage.md`.

use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::ops::RangeInclusive;

/// The three pages of the stock gamepad Lua use 181..=264, the stance bars start at 265.
const PLAYER_STORAGE: RangeInclusive<u32> = 181..=360;
/// The gamepad part of the pet action array. The normal pet bar is 1..=10.
const PET_STORAGE: RangeInclusive<u32> = 11..=18;
const SLOTS_PER_BAR: i32 = 8;
/// The bar of bonus bar offset 1 starts at 265.
const STANCE_BAR_BASE: i32 = 257;

/// `Enum.ActionBarSet.Gamepad`. A search in this set gives no value on a miss: INFERRED from
/// `ActionButtonUtil.lua:418-424,463-466`, where nil means "missing from all bars".
pub(crate) const GAMEPAD_SET: Val = Val::Num(2.0);

pub(crate) fn is_player_storage_slot(slot: u32) -> bool {
    PLAYER_STORAGE.contains(&slot)
}

pub(crate) fn is_pet_storage_slot(slot: u32) -> bool {
    PET_STORAGE.contains(&slot)
}

/// Does `Enum.ActionBarSet` in `set` include the gamepad or the ordinary slots?
pub(crate) fn set_includes(set: Val, is_gamepad: bool) -> bool {
    match set {
        Val::Num(1.0) => !is_gamepad,
        Val::Num(2.0) => is_gamepad,
        Val::Num(3.0) | Val::Nil => true,
        _ => false,
    }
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

/// One nil without a bonus bar, and for a bar that starts above the storage.
fn first_stance_slot(state: &mut LuaState) -> LuaResult<u32> {
    let bar = crate::lua_api::methods::borrow_state(state)?.bonus_bar_index;
    let slot = match crate::lua_api::globals::action_bar_api::bonus_bar_offset(bar) {
        0 => None,
        offset => u32::try_from(STANCE_BAR_BASE + SLOTS_PER_BAR * offset).ok(),
    };
    let slot = slot.filter(|&slot| is_player_storage_slot(slot));
    state.push(slot.map_or(Val::Nil, |slot| Val::Num(f64::from(slot))));
    Ok(1)
}

// GamepadUIDocumentation.lua:38-66 on both clients.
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
    validate_slot(state, PLAYER_STORAGE)
}

fn validate_possess_slot(state: &mut LuaState) -> LuaResult<u32> {
    validate_slot(state, PET_STORAGE)
}

fn validate_slot(state: &mut LuaState, storage: RangeInclusive<u32>) -> LuaResult<u32> {
    let value =
        rilua::table_security::unwrap_secret(state, crate::lua_bridge::stack_val(state, 1))?;
    let Val::Num(slot) = value else {
        return Err(rilua::runtime_error(
            "gamepad storage slot must be a number",
        ));
    };
    let range = f64::from(*storage.start())..=f64::from(*storage.end());
    state.push(Val::Bool(slot.fract() == 0.0 && range.contains(&slot)));
    Ok(1)
}

fn first_player_slot(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(f64::from(*PLAYER_STORAGE.start())));
    Ok(1)
}

fn first_pet_slot(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(f64::from(*PET_STORAGE.start())));
    Ok(1)
}
