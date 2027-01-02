//! The spell flyouts: those of the host, else those of the class tables. See
//! `docs/specs/spell-book-flyouts.md`.

#[cfg(ptr_forever_api)]
pub mod structured;

use crate::c_api::spell_overrides::replacement;
use crate::lua_api::SimState;
use crate::lua_api::globals::spellbook_data::{flyouts, player_knows_spell, spell_metadata};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, table_get, val_to_string};
use crate::lua_api::state::{SpellFlyoutInfo, SpellFlyoutSlot};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use std::collections::HashMap;

/// The globals of every client but Wrath, which reads the same catalog.
pub fn register_globals(state: &mut LuaState) -> LuaResult<()> {
    table_set_rust_fn_static(state, state.global, "GetFlyoutID", flyout_id)?;
    table_set_rust_fn_static(state, state.global, "GetNumFlyouts", num_flyouts)
}

pub fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetSpellFlyouts", replace_catalog)
}

/// The flyouts of the host, else all rows of the table (INFERRED: also those of other classes, which
/// are not known).
fn order(sim: &SimState) -> Vec<u32> {
    if sim.spell_flyout_order.is_empty() {
        flyouts::all().iter().map(|flyout| flyout.id).collect()
    } else {
        sim.spell_flyout_order.clone()
    }
}

/// The flyout of the host, or the row of the table with what the player knows.
pub(crate) fn info(sim: &SimState, id: u32) -> Option<SpellFlyoutInfo> {
    let supplied = sim.spell_flyouts.get(&id).cloned();
    supplied.or_else(|| Some(table_info(sim, flyouts::flyout(id)?)))
}

fn table_info(sim: &SimState, flyout: &flyouts::Flyout) -> SpellFlyoutInfo {
    let is_of_player = flyouts::is_of_player(sim, flyout);
    let slots: Vec<_> = (flyout.spells.iter())
        .map(|&spell_id| SpellFlyoutSlot {
            spell_id,
            override_spell_id: replacement(sim, spell_id),
            is_known: is_of_player && player_knows_spell(sim, spell_id),
            spell_name: spell_metadata(spell_id).map(|(name, ..)| name.to_string()),
            spec_id: None,
        })
        .collect();
    SpellFlyoutInfo {
        name: flyout.name.to_string(),
        description: flyout.description.to_string(),
        is_known: slots.iter().any(|slot| slot.is_known),
        texture_id: Some(flyout.icon_id),
        slots,
    }
}

pub fn num_flyouts(state: &mut LuaState) -> LuaResult<u32> {
    let count = order(&*borrow_state(state)?).len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

pub fn flyout_id(state: &mut LuaState) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1)?;
    let ids = order(&*borrow_state(state)?);
    let id = index
        .checked_sub(1)
        .and_then(|i| ids.get(i as usize).copied());
    let Some(id) = id else { return Ok(0) };
    state.push(Val::Num(f64::from(id)));
    Ok(1)
}

fn replace_catalog(state: &mut LuaState) -> LuaResult<u32> {
    let rows = read_array(state, stack_val(state, 1))?;
    let mut order = Vec::with_capacity(rows.len());
    let mut catalog = HashMap::with_capacity(rows.len());
    for row in rows {
        require_table(row)?;
        let id = required_id(state, row, "flyoutID")?;
        let info = decode_flyout(state, row)?;
        if catalog.insert(id, info).is_some() {
            return Err(runtime_error("SetSpellFlyouts: duplicate flyoutID"));
        }
        order.push(id);
    }
    let mut sim = borrow_state_mut(state)?;
    sim.spell_flyout_order = order;
    sim.spell_flyouts = catalog;
    Ok(0)
}

fn decode_flyout(state: &mut LuaState, row: Val) -> LuaResult<SpellFlyoutInfo> {
    let name = required_text(state, row, "name")?;
    let description = required_text(state, row, "description")?;
    let is_known = required_bool(state, row, "isKnown")?;
    let texture_id = optional_texture_id(state, row)?;
    let slot_rows = table_get(state, row, "slots");
    let slots = read_array(state, slot_rows)?
        .into_iter()
        .map(|slot| decode_slot(state, slot))
        .collect::<LuaResult<_>>()?;
    Ok(SpellFlyoutInfo {
        name,
        description,
        is_known,
        texture_id,
        slots,
    })
}

fn optional_texture_id(state: &mut LuaState, row: Val) -> LuaResult<Option<u32>> {
    match table_get(state, row, "textureID") {
        Val::Nil => Ok(None),
        value => read_id(value, "textureID").map(Some),
    }
}

fn decode_slot(state: &mut LuaState, row: Val) -> LuaResult<SpellFlyoutSlot> {
    require_table(row)?;
    let spell_name = optional_name(state, row)?;
    let spec_id = optional_spec(state, row)?;
    Ok(SpellFlyoutSlot {
        spell_id: required_id(state, row, "spellID")?,
        override_spell_id: required_id(state, row, "overrideSpellID")?,
        is_known: required_bool(state, row, "isKnown")?,
        spell_name,
        spec_id,
    })
}

fn optional_name(state: &mut LuaState, row: Val) -> LuaResult<Option<String>> {
    let name = table_get(state, row, "name");
    match name {
        Val::Nil => Ok(None),
        Val::Str(_) => val_to_string(state, name)
            .map(Some)
            .ok_or_else(|| runtime_error("SetSpellFlyouts: invalid name")),
        _ => Err(runtime_error(
            "SetSpellFlyouts: name must be a string or nil",
        )),
    }
}

fn optional_spec(state: &mut LuaState, row: Val) -> LuaResult<Option<i32>> {
    let spec = table_get(state, row, "specID");
    if matches!(spec, Val::Nil) {
        return Ok(None);
    }
    i32::try_from(read_id(spec, "specID")?)
        .map(Some)
        .map_err(|_| runtime_error("SetSpellFlyouts: specID out of range"))
}

fn require_table(value: Val) -> LuaResult<()> {
    if matches!(value, Val::Table(_)) {
        Ok(())
    } else {
        Err(runtime_error("SetSpellFlyouts: expected row table"))
    }
}

fn read_array(state: &LuaState, value: Val) -> LuaResult<Vec<Val>> {
    let Val::Table(reference) = value else {
        return Err(runtime_error("SetSpellFlyouts: expected array"));
    };
    let table = state
        .gc
        .tables
        .get(reference)
        .ok_or_else(|| runtime_error("SetSpellFlyouts: array unavailable"))?;
    let length = table.len(&state.gc.string_arena);
    let values: Vec<_> = (1..=length)
        .map(|index| table.get_int(index as i64))
        .collect();
    let extra_array = table
        .array_slice()
        .iter()
        .skip(length)
        .any(|value| !matches!(value, Val::Nil));
    let extra_hash = table.hash_entries().iter().any(|(key, value)| {
        !matches!(value, Val::Nil)
            && !matches!(key, Val::Num(i) if *i >= 1.0 && *i <= length as f64 && i.fract() == 0.0)
    });
    if extra_array || extra_hash || values.iter().any(|value| matches!(value, Val::Nil)) {
        return Err(runtime_error(
            "SetSpellFlyouts: expected dense one-based array",
        ));
    }
    Ok(values)
}

fn required_id(state: &mut LuaState, row: Val, field: &str) -> LuaResult<u32> {
    read_id(table_get(state, row, field), field)
}

fn read_id(value: Val, field: &str) -> LuaResult<u32> {
    match value {
        Val::Num(id) if (0.0..=f64::from(u32::MAX)).contains(&id) && id.fract() == 0.0 => {
            Ok(id as u32)
        }
        _ => Err(runtime_error(format!(
            "SetSpellFlyouts: {field} must be an unsigned integer"
        ))),
    }
}

fn required_text(state: &mut LuaState, row: Val, field: &str) -> LuaResult<String> {
    let value = table_get(state, row, field);
    if matches!(value, Val::Str(_)) {
        if let Some(text) = val_to_string(state, value) {
            return Ok(text);
        }
    }
    Err(runtime_error(format!(
        "SetSpellFlyouts: {field} must be a string"
    )))
}

fn required_bool(state: &mut LuaState, row: Val, field: &str) -> LuaResult<bool> {
    match table_get(state, row, field) {
        Val::Bool(flag) => Ok(flag),
        _ => Err(runtime_error(format!(
            "SetSpellFlyouts: {field} must be a boolean"
        ))),
    }
}
