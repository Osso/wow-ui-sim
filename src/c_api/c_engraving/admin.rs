//! `A_Admin` inputs of the engraving model (docs/admin-api/engraving.md).
use super::super::engraving_inputs::{EngravingData, EngravingRune};
use super::is_modeled;
use crate::lua_api::methods::{borrow_state_mut, table_get, val_to_string};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    if !is_modeled() {
        return Ok(builder);
    }
    builder
        .set_function("SetEngravingEnabled", set_enabled)?
        .set_function("SetEngravingRune", set_rune)?
        .set_function("ClearEngravingRunes", clear_runes)
}

fn set_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.engraving.enabled = Some(enabled);
    Ok(0)
}

/// Adds a rune, or replaces the rune with the same `skillLineAbilityID`.
fn set_rune(state: &mut LuaState) -> LuaResult<u32> {
    let row = stack_val(state, 1);
    let rune = decode_rune(state, row)?;
    let runes = &mut borrow_state_mut(state)?.engraving.runes;
    let id = rune.data.skill_line_ability_id;
    match runes
        .iter_mut()
        .find(|old| old.data.skill_line_ability_id == id)
    {
        Some(old) => *old = rune,
        None => runes.push(rune),
    }
    Ok(0)
}

fn clear_runes(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.engraving.runes.clear();
    Ok(0)
}

fn field_error(field: &str, expected: &str) -> rilua::LuaError {
    runtime_error(format!(
        "A_Admin.SetEngravingRune: {field} must be {expected}"
    ))
}

fn integer(value: Val, field: &str) -> LuaResult<i32> {
    match value {
        Val::Num(number) if number.fract() == 0.0 => Ok(number as i32),
        _ => Err(field_error(field, "an integer")),
    }
}

fn read_integer(state: &mut LuaState, row: Val, field: &str) -> LuaResult<i32> {
    let value = table_get(state, row, field);
    integer(value, field)
}

fn read_boolean(state: &mut LuaState, row: Val, field: &str) -> LuaResult<bool> {
    match table_get(state, row, field) {
        Val::Bool(value) => Ok(value),
        _ => Err(field_error(field, "a boolean")),
    }
}

fn read_spells(state: &mut LuaState, row: Val) -> LuaResult<Vec<i32>> {
    const FIELD: &str = "learnedAbilitySpellIDs";
    let Val::Table(array) = table_get(state, row, FIELD) else {
        return Err(field_error(FIELD, "an array"));
    };
    let values: Vec<Val> = state.gc.tables.get(array).map_or_else(Vec::new, |table| {
        let length = table.len(&state.gc.string_arena) as i64;
        (1..=length).map(|index| table.get_int(index)).collect()
    });
    values
        .into_iter()
        .map(|value| integer(value, FIELD))
        .collect()
}

/// Every `EngravingData` field, plus `known` and `equipped`. None has a default.
fn decode_rune(state: &mut LuaState, row: Val) -> LuaResult<EngravingRune> {
    if !matches!(row, Val::Table(_)) {
        return Err(field_error("rune", "a table"));
    }
    let name = table_get(state, row, "name");
    let name = val_to_string(state, name).ok_or_else(|| field_error("name", "a string"))?;
    Ok(EngravingRune {
        data: EngravingData {
            skill_line_ability_id: read_integer(state, row, "skillLineAbilityID")?,
            item_enchantment_id: read_integer(state, row, "itemEnchantmentID")?,
            name,
            icon_texture: read_integer(state, row, "iconTexture")?,
            equipment_slot: read_integer(state, row, "equipmentSlot")?,
            level: read_integer(state, row, "level")?,
            learned_ability_spell_ids: read_spells(state, row)?,
        },
        known: read_boolean(state, row, "known")?,
        equipped: read_boolean(state, row, "equipped")?,
    })
}
