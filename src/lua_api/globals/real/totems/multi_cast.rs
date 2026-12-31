//! The totem bar: which totems a slot accepts, and its action slots (clean-room 548).

use crate::c_api::action_macros::clear_slot;
use crate::c_api::number_argument::truncated_integer;
use crate::lua_api::globals::inventory_verbs::{
    fire_actionbar_slot_changed, queue_actionbar_update_cooldown,
};
use crate::lua_api::globals::real::stdlib_arguments::coerce_number;
use crate::lua_api::globals::state_backed_queries::dispatch_formatted_game_error;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};
use std::ops::RangeInclusive;

/// Three pages with one action for each of the four totem slots.
const ACTION_SLOTS: RangeInclusive<i32> = 133..=144;

/// INFERRED: names of the totem categories, in the order of the totem slots.
const CATEGORY_NAMES: [&str; 4] = ["Fire Totem", "Earth Totem", "Water Totem", "Air Totem"];

/// The known totem spells for each totem slot, supplied by the host.
pub type MultiCastTotems = [Vec<u32>; 4];

pub(super) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetMultiCastTotemSpells", get_multi_cast_totem_spells)?;
    LuaApiMut::register_function(lua, "SetMultiCastSpell", set_multi_cast_spell)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetMultiCastTotemSpells", supply_totem_spells)
}

/// `A_Admin.SetMultiCastTotemSpells(totemSlot, spellID, ...)`
fn supply_totem_spells(state: &mut LuaState) -> LuaResult<u32> {
    let count = (state.top - state.base) as i32;
    let slot = i32::from_stack(state, 1)?;
    if !(1..=4).contains(&slot) {
        return Err(runtime_error(
            "A_Admin.SetMultiCastTotemSpells: the totem slot must be 1 to 4",
        ));
    }
    let spells = (2..=count)
        .map(|index| u32::from_stack(state, index))
        .collect::<LuaResult<Vec<_>>>()?;
    borrow_state_mut(state)?.multi_cast_totems[category_index(slot)] = spells;
    Ok(0)
}

/// The actions repeat the totem slots 1 to 4, so one rule serves both kinds of index.
fn category_index(slot: i32) -> usize {
    (slot - 1).rem_euclid(4) as usize
}

/// INFERRED from `MultiCastActionBarFrame.lua:267,626`: the argument is a totem slot or an action,
/// and each spell is a separate value.
fn get_multi_cast_totem_spells(state: &mut LuaState) -> LuaResult<u32> {
    let Some(slot) = coerce_number(state, stack_val(state, 1)) else {
        return Ok(0);
    };
    let slot = truncated_integer(slot)?;
    if !(1..=4).contains(&slot) && !ACTION_SLOTS.contains(&slot) {
        return Ok(0);
    }
    let spells = borrow_state(state)?.multi_cast_totems[category_index(slot)].clone();
    for spell in &spells {
        state.push(Val::Num(f64::from(*spell)));
    }
    Ok(spells.len() as u32)
}

fn set_multi_cast_spell(state: &mut LuaState) -> LuaResult<u32> {
    let action = coerce_number(state, stack_val(state, 1));
    let spell = coerce_number(state, stack_val(state, 2));
    if action.is_none() && spell.is_none() {
        return Err(runtime_error("Usage: SetMultiCastSpell(slot, spellID)"));
    }
    let action = truncated_integer(action.unwrap_or(0.0))?;
    if !ACTION_SLOTS.contains(&action) {
        return Ok(0);
    }
    let spell = truncated_integer(spell.unwrap_or(0.0))? as u32;
    if spell != 0 && !accepts_spell(state, action, spell)? {
        return refuse_spell(state, action);
    }
    assign_spell(state, action as u32, spell)
}

fn accepts_spell(state: &LuaState, action: i32, spell: u32) -> LuaResult<bool> {
    Ok(borrow_state(state)?.multi_cast_totems[category_index(action)].contains(&spell))
}

fn refuse_spell(state: &mut LuaState, action: i32) -> LuaResult<u32> {
    dispatch_formatted_game_error(
        state,
        "LE_GAME_ERR_MULTI_CAST_ACTION_TOTEM_S",
        "ERR_MULTI_CAST_ACTION_TOTEM_S",
        ("%s", CATEGORY_NAMES[category_index(action)]),
    )?;
    Ok(0)
}

/// Spell 0 clears the action. A spell that is there already changes nothing.
fn assign_spell(state: &mut LuaState, action: u32, spell: u32) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        if spell != 0 && sim.action_bars.get(&action) == Some(&spell) {
            return Ok(0);
        }
        clear_slot(&mut sim, action);
        if spell != 0 {
            sim.action_bars.insert(action, spell);
        }
    }
    fire_actionbar_slot_changed(state, action);
    queue_actionbar_update_cooldown(state)?;
    Ok(0)
}
