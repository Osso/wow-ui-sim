//! Shared positional macro mutation model and legacy Lua API adapters.
use super::macro_getters::{ACCOUNT_SLOTS, CHARACTER_SLOTS, is_occupied};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::MacroInfo;
use crate::lua_api::state_types::CursorInfo;
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn stack_string(state: &mut LuaState, index: i32) -> Option<String> {
    Option::<String>::from_stack(state, index).ok().flatten()
}

/// Resolve a macro reference to a 0-based slot index within the macro table. VERIFIED on Mists and
/// Retail for `RunMacro` (clean room answer 113), INFERRED elsewhere: number conversion comes
/// first, a number that names no slot is not tried as a name, and names ignore ASCII case.
pub(crate) fn resolve_macro_slot(
    state: &mut LuaState,
    index: i32,
    macros: &[MacroInfo],
) -> Option<usize> {
    match stack_val(state, index) {
        Val::Num(number) => macro_slot_of_number(number),
        Val::Str(_) => {
            let name = stack_string(state, index)?;
            match crate::c_api::parse_numeric_string(name.as_bytes()) {
                Some(number) => macro_slot_of_number(number),
                None => macros
                    .iter()
                    .position(|entry| entry.name.eq_ignore_ascii_case(&name)),
            }
        }
        _ => None,
    }
}

fn macro_slot_of_number(number: f64) -> Option<usize> {
    const NATIVE_SLOTS: usize = 240;
    (number as usize)
        .checked_sub(1)
        .filter(|&slot| slot < NATIVE_SLOTS)
}

/// `EditMacro(index_or_name, name?, icon?, body?)` — update a macro slot
/// in-place. Passing an index beyond current length grows the macro table
/// with empty entries until the slot exists.
pub(crate) fn edit_macro(state: &mut LuaState) -> LuaResult<u32> {
    let macros = borrow_state(state)?.macros.clone();
    let Some(slot) = resolve_macro_slot(state, 1, &macros) else {
        return Ok(0);
    };
    let new_name = stack_string(state, 2);
    let new_icon = match stack_val(state, 3) {
        Val::Nil => None,
        _ => Some(macro_icon_argument(state, 3)?),
    };
    let new_body = stack_string(state, 4);
    update_macro_record(state, slot, new_name, new_icon, new_body)?;
    publish_macro_change(state, (slot + 1) as u32)?;
    state.push(Val::Num((slot + 1) as f64));
    Ok(1)
}

fn update_macro_record(
    state: &LuaState,
    slot: usize,
    name: Option<String>,
    icon: Option<String>,
    body: Option<String>,
) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    let length = sim.macros.len().max(slot + 1);
    sim.macros.resize_with(length, MacroInfo::default);
    let entry = &mut sim.macros[slot];
    if let Some(name) = name {
        entry.name = name;
    }
    if let Some(icon) = icon {
        entry.icon = icon;
    }
    if let Some(body) = body {
        entry.body = body;
        // INFERRED: the client reads the new text, and an addon has to assign again.
        entry.assigned = None;
    }
    Ok(())
}

/// VERIFIED on Mists and Forever (clean room answer 159), INFERRED elsewhere: a created
/// or edited macro sends `UPDATE_MACROS` first, then its action slots, inside the call.
fn publish_macro_change(state: &mut LuaState, id: u32) -> LuaResult<()> {
    dispatch_update_macros(state)?;
    publish_macro_slots(state, id)
}

/// The change event of each action slot with the macro.
pub(super) fn publish_macro_slots(state: &mut LuaState, id: u32) -> LuaResult<()> {
    let mut slots: Vec<_> = borrow_state(state)?
        .action_macros
        .iter()
        .filter_map(|(&slot, &macro_id)| (macro_id == id).then_some(slot))
        .collect();
    dispatch_macro_slot_changes(state, &mut slots)
}

fn dispatch_update_macros(state: &mut LuaState) -> LuaResult<()> {
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(state, "UPDATE_MACROS", &[])
}

fn dispatch_macro_slot_changes(state: &mut LuaState, slots: &mut [u32]) -> LuaResult<()> {
    slots.sort_unstable();
    for &slot in slots.iter() {
        crate::lua_api::globals::state_backed_queries::dispatch_event_now(
            state,
            "ACTIONBAR_SLOT_CHANGED",
            &[Val::Num(f64::from(slot))],
        )?;
    }
    Ok(())
}

/// Look up an occupied macro slot by its exact name.
pub(crate) fn get_macro_index_by_name(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let index = {
        let sim = borrow_state(state)?;
        sim.macros
            .iter()
            .position(|entry| !entry.name.is_empty() && entry.name == name)
            .map_or(0, |slot| slot + 1)
    };
    state.push(Val::Num(index as f64));
    Ok(1)
}

// INFERRED R88h121: the original icon picker supplies a file data ID or path.
fn macro_icon_argument(state: &mut LuaState, index: i32) -> LuaResult<String> {
    match stack_val(state, index) {
        // VERIFIED Wrath Blizzard_MacroUI.lua:339-341: the picker supplies its list index.
        #[cfg(feature = "client-wrath")]
        Val::Num(id) => super::wrath_globals::macros::icon_at(id)
            .map(str::to_string)
            .ok_or_else(|| rilua::runtime_error("macro icon index is out of range")),
        #[cfg(not(feature = "client-wrath"))]
        Val::Num(id) if id.is_finite() && id >= 0.0 && id.fract() == 0.0 => Ok(id.to_string()),
        _ => String::from_stack(state, index),
    }
}

/// Allocates the first unused slot in the simulator's account/character range.
pub(crate) fn create_macro(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let icon = macro_icon_argument(state, 2)?;
    if super::protected_globals::refused_inside(state, "CreateMacro")? {
        return Ok(0);
    }
    // The selected MacroPopupFrame passes nil before the user edits the body.
    let body = Option::<String>::from_stack(state, 3)?.unwrap_or_default();
    let per_character = Option::<bool>::from_stack(state, 4)?.unwrap_or(false);
    if name.is_empty() {
        return Err(rilua::runtime_error("macro name must not be empty"));
    }
    let range = if per_character {
        ACCOUNT_SLOTS..ACCOUNT_SLOTS + CHARACTER_SLOTS
    } else {
        0..ACCOUNT_SLOTS
    };
    let id = {
        let mut sim = borrow_state_mut(state)?;
        let slot = range
            .into_iter()
            .find(|&slot| {
                sim.macros
                    .get(slot)
                    .is_none_or(|entry| entry.name.is_empty())
            })
            .ok_or_else(|| rilua::runtime_error("macro storage is full"))?;
        let length = sim.macros.len().max(slot + 1);
        sim.macros.resize_with(length, MacroInfo::default);
        sim.macros[slot] = MacroInfo {
            name,
            icon,
            body,
            ..MacroInfo::default()
        };
        slot + 1
    };
    publish_macro_change(state, id as u32)?;
    state.push(Val::Num(id as f64));
    Ok(1)
}

/// Compact the affected tab and preserve references to surviving macros.
pub(crate) fn delete_macro(state: &mut LuaState) -> LuaResult<u32> {
    let macros = borrow_state(state)?.macros.clone();
    let Some(slot) = resolve_macro_slot(state, 1, &macros).filter(|&slot| slot < macros.len())
    else {
        return Ok(0);
    };
    let mut sim = borrow_state_mut(state)?;
    if !is_occupied(&sim.macros[slot]) {
        return Ok(0);
    }
    let end = macro_partition_end(slot).min(sim.macros.len());
    sim.macros[slot..end].rotate_left(1);
    sim.macros[end - 1] = MacroInfo::default();
    let deleted = (slot + 1) as u32;
    let mut cleared = sim
        .action_macros
        .iter()
        .filter_map(|(&slot, &id)| (id == deleted).then_some(slot))
        .collect::<Vec<_>>();
    remap_macro_references(&mut sim, deleted, end as u32);
    drop(sim);
    // VERIFIED R88h220 (Retail) and answer 159 (Mists, Forever), INFERRED elsewhere: the
    // cleared slots come before UPDATE_MACROS.
    dispatch_macro_slot_changes(state, &mut cleared)?;
    dispatch_update_macros(state)?;
    Ok(0)
}

fn macro_partition_end(slot: usize) -> usize {
    let character_end = ACCOUNT_SLOTS + CHARACTER_SLOTS;
    if slot < ACCOUNT_SLOTS {
        ACCOUNT_SLOTS
    } else if slot < character_end {
        character_end
    } else {
        usize::MAX
    }
}

fn remap_macro_references(sim: &mut crate::lua_api::SimState, deleted: u32, end: u32) {
    let remap = |id| {
        if id == deleted {
            None
        } else if id > deleted && id <= end {
            Some(id - 1)
        } else {
            Some(id)
        }
    };
    sim.action_macros.retain(|_, id| {
        let Some(new_id) = remap(*id) else {
            return false;
        };
        *id = new_id;
        true
    });
    sim.usability_watch.mark_dirty();
    if let Some(CursorInfo::Macro { macro_index }) = sim.cursor_item {
        sim.cursor_item = remap(macro_index).map(|macro_index| CursorInfo::Macro { macro_index });
    }
}
