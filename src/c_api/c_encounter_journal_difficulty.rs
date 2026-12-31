//! Encounter Journal difficulty queries backed by selected-instance map data.

use crate::c_api::helpers::ensure_namespace;
use crate::c_api::map_difficulty::selected_instance_has_difficulty;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function(
        "SetEncounterJournalDifficultyMask",
        set_instance_difficulty_mask,
    )
}

fn set_instance_difficulty_mask(state: &mut LuaState) -> LuaResult<u32> {
    let instance_id = u32::from_stack(state, 1)?;
    let mask = u64::try_from(i64::from_stack(state, 2)?)
        .map_err(|_| runtime_error("A_Admin.SetEncounterJournalDifficultyMask: invalid mask"))?;
    borrow_state_mut(state)?
        .encounter_journal
        .instance_difficulty_masks
        .insert(instance_id, mask);
    Ok(0)
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_EncounterJournal")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetBaseDifficultyID",
        get_base_difficulty_id,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "InstanceHasDifficultyID",
        instance_has_difficulty_id,
    )
}

pub(crate) fn get_base_difficulty_id(state: &mut LuaState) -> LuaResult<u32> {
    // INFERRED (Retail 12.1.5.70688, R88gb): identity mapping outside 233 and 250.
    let difficulty_id = i32::from_stack(state, 1)? as i16;
    let base_difficulty_id = base_difficulty_id(i32::from(difficulty_id));
    state.push(Val::Num(f64::from(base_difficulty_id)));
    Ok(1)
}

fn instance_has_difficulty_id(state: &mut LuaState) -> LuaResult<u32> {
    // INFERRED (Retail 12.1.5.70688 / Forever 1.60.1.70707, R88gb): no instance argument.
    let difficulty_id = i32::from_stack(state, 1)?;
    let has_difficulty_id = selected_instance_has_difficulty(state, difficulty_id)?;
    state.push(Val::Bool(has_difficulty_id));
    Ok(1)
}

pub(crate) fn ej_is_valid_instance_difficulty(state: &mut LuaState) -> LuaResult<u32> {
    // UNKNOWN (Retail 12.1.5.70688 / Forever 1.60.1.70707, R88gb): narrowing is not proved.
    // UNKNOWN (same builds, R88gb.1): no mask producer or named DB2 field is identified.
    let difficulty_id = i32::from_stack(state, 1).unwrap_or(0);
    let base_id = base_difficulty_id(difficulty_id);
    let mask = selected_instance_mask(state)?;
    let mask_matches = (1..=63).contains(&base_id) && mask & (1_u64 << (base_id - 1)) != 0;
    let is_valid = mask_matches && selected_instance_has_difficulty(state, difficulty_id)?;
    state.push(Val::Bool(is_valid));
    Ok(1)
}

fn selected_instance_mask(state: &LuaState) -> LuaResult<u64> {
    let journal = &borrow_state(state)?.encounter_journal;
    Ok(journal
        .instance_difficulty_masks
        .get(&journal.current_instance)
        .copied()
        .unwrap_or(0))
}

fn base_difficulty_id(difficulty_id: i32) -> i32 {
    match difficulty_id {
        233 => 16,
        250 => 17,
        other => other,
    }
}
