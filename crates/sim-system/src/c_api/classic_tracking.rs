//! Minimap tracking of Wrath, Mists, Era and Anniversary. The rows are the tracking
//! spells that the player knows, and at most one is active. Town services have no rows.
//! See `docs/specs/classic-tracking.md`.

use super::helpers::ensure_namespace;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::real::texture_result::texture_value;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_string_static, create_table_with_fields,
};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
pub(crate) use sim_base::c_api::classic_tracking::UPDATE_EVENT;
pub(crate) use sim_base::c_api::classic_tracking::active;
pub(crate) use sim_base::c_api::classic_tracking::choose;
use sim_base::c_api::classic_tracking::rows;

fn set(state: &mut LuaState, spell: Option<u32>) -> LuaResult<()> {
    let changed = choose(&mut *borrow_state_mut(state)?, spell);
    if changed {
        fire_named_event_state(state, UPDATE_EVENT, &[]);
    }
    Ok(())
}

/// The spell of the one-based menu row in the first argument.
fn argument_row(state: &mut LuaState) -> LuaResult<Option<u32>> {
    let Some(index) = Option::<u32>::from_stack(state, 1)? else {
        return Ok(None);
    };
    let sim = borrow_state(state)?;
    let row = index
        .checked_sub(1)
        .and_then(|index| rows(&sim).nth(index as usize));
    Ok(row)
}

pub fn register(state: &mut LuaState) -> LuaResult<()> {
    let global = state.global;
    table_set_rust_fn_static(state, global, "GetTrackingTexture", get_tracking_texture)?;
    if ACTIVE == ClientProfile::Wrath {
        register_wrath(state)
    } else {
        register_classic(state)
    }
}

/// The 3.3.5a UI calls the tracking functions as globals.
fn register_wrath(state: &mut LuaState) -> LuaResult<()> {
    let global = state.global;
    table_set_rust_fn_static(state, global, "GetNumTrackingTypes", get_num_tracking_types)?;
    table_set_rust_fn_static(state, global, "GetTrackingInfo", get_wrath_tracking_info)?;
    table_set_rust_fn_static(state, global, "SetTracking", set_wrath_tracking)
}

fn register_classic(state: &mut LuaState) -> LuaResult<()> {
    let global = state.global;
    table_set_rust_fn_static(state, global, "CancelTrackingBuff", clear_tracking)?;
    let map = ensure_namespace(state, "C_Minimap")?;
    table_set_rust_fn_static(state, map, "GetNumTrackingTypes", get_num_tracking_types)?;
    table_set_rust_fn_static(state, map, "GetTrackingInfo", get_tracking_info)?;
    table_set_rust_fn_static(state, map, "SetTracking", set_tracking)?;
    table_set_rust_fn_static(state, map, "ClearAllTracking", clear_tracking)
}

fn get_num_tracking_types(state: &mut LuaState) -> LuaResult<u32> {
    let count = rows(&*borrow_state(state)?).count();
    state.push(Val::Num(count as f64));
    Ok(1)
}

/// The name and the icon of a tracking spell.
fn name_and_icon(state: &mut LuaState, id: u32) -> (Val, Val) {
    let Some((name, _, icon)) = crate::lua_api::globals::spellbook_data::spell_metadata(id) else {
        return (Val::Nil, Val::Nil);
    };
    let name = create_string(state, name);
    (name, texture_value(state, icon))
}

/// `name, texture, active, category`; an unknown row returns no value.
fn get_wrath_tracking_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(id) = argument_row(state)? else {
        return Ok(0);
    };
    let is_active = active(&*borrow_state(state)?) == Some(id);
    let (name, icon) = name_and_icon(state, id);
    let category = create_string_static(state, "spell");
    state.push(name);
    state.push(icon);
    state.push(Val::Bool(is_active));
    state.push(category);
    Ok(4)
}

/// `MinimapScriptTrackingInfo`, or nil. INFERRED: `subType` -1; the Mists catalog has
/// no hunter tracking spell, which the stock menu puts in a group of its own.
fn get_tracking_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(id) = argument_row(state)? else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let is_active = active(&*borrow_state(state)?) == Some(id);
    let (name, icon) = name_and_icon(state, id);
    let category = create_string_static(state, "spell");
    let info = create_table_with_fields(
        state,
        &[
            ("name", name),
            ("texture", icon),
            ("active", Val::Bool(is_active)),
            ("type", category),
            ("subType", Val::Num(-1.0)),
            ("spellID", Val::Num(f64::from(id))),
        ],
    );
    state.push(info);
    Ok(1)
}

/// `SetTracking(id)`; nil turns tracking off and an unknown row does nothing.
fn set_wrath_tracking(state: &mut LuaState) -> LuaResult<u32> {
    let spell = argument_row(state)?;
    if spell.is_some() || matches!(stack_val(state, 1), Val::Nil) {
        set(state, spell)?;
    }
    Ok(0)
}

/// `C_Minimap.SetTracking(index, on)`.
fn set_tracking(state: &mut LuaState) -> LuaResult<u32> {
    let Some(spell) = argument_row(state)? else {
        return Ok(0);
    };
    let chosen = if bool::from_stack(state, 2)? {
        Some(spell)
    } else {
        active(&*borrow_state(state)?).filter(|&id| id != spell)
    };
    set(state, chosen)?;
    Ok(0)
}

fn clear_tracking(state: &mut LuaState) -> LuaResult<u32> {
    set(state, None)?;
    Ok(0)
}

/// The icon of the active spell. INFERRED: without one, the classic UI hides its
/// frame on nil, and Wrath shows its `None` icon.
fn get_tracking_texture(state: &mut LuaState) -> LuaResult<u32> {
    let spell = active(&*borrow_state(state)?);
    let texture = match spell {
        Some(id) => name_and_icon(state, id).1,
        None if ACTIVE == ClientProfile::Wrath => {
            create_string_static(state, r"Interface\Minimap\Tracking\None")
        }
        None => Val::Nil,
    };
    state.push(texture);
    Ok(1)
}
