//! Macro action associations; directive recognition is a simulator assumption.
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::SimState;
use crate::lua_api::state_types::MacroInfo;
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};

mod action_info;
#[cfg(modern_retail_api)]
mod known_spell;
mod mount_spells;
mod resolved;
pub(crate) use action_info::macro_action_info;
#[cfg(modern_retail_api)]
pub(crate) use known_spell::find_known_spell;
#[cfg(not(collections_api))]
pub(crate) use mount_spells::find_mount_spell;
pub(crate) use mount_spells::{
    collected_mounts, is_collected_mount_spell, is_mount_spell, known_mount_spells,
};
pub(crate) use resolved::{
    MacroTarget, ResolvedAction, action_target, resolve_action, resolve_macro, resolve_slot_macro,
    takes_attack_branch, target_without_macro,
};

pub fn clear_slot(sim: &mut SimState, slot: u32) {
    sim.action_bars.remove(&slot);
    sim.action_collections.remove(&slot);
    sim.action_outfits.remove(&slot);
    sim.action_macros.remove(&slot);
    sim.equipped_gear_outfit_action_slots.remove(&slot);
    // Each write of a slot comes through here or marks by itself.
    sim.usability_watch.mark_dirty();
}

pub(crate) fn clear_all_slots(sim: &mut SimState) {
    sim.action_macros.clear();
    sim.action_bars.clear();
    sim.action_collections.clear();
    sim.action_outfits.clear();
    sim.equipped_gear_outfit_action_slots.clear();
    sim.usability_watch.mark_dirty();
}

pub fn assign_macro(sim: &mut SimState, slot: u32, id: u32) -> LuaResult<()> {
    let exists = id
        .checked_sub(1)
        .and_then(|index| sim.macros.get(index as usize))
        .is_some_and(|entry| !entry.name.is_empty());
    if slot == 0 || !exists {
        return Err(runtime_error(
            "macro action requires a positive slot and existing macro",
        ));
    }
    clear_slot(sim, slot);
    sim.action_macros.insert(slot, id);
    Ok(())
}

pub(crate) fn macro_at_action_slot(sim: &SimState, slot: u32) -> Option<&MacroInfo> {
    let index = sim.action_macros.get(&slot)?.checked_sub(1)?;
    sim.macros
        .get(index as usize)
        .filter(|entry| !entry.name.is_empty())
}

pub fn set_macro_action_slot(state: &mut LuaState) -> LuaResult<u32> {
    let slot = u32::from_stack(state, 1)?;
    let id = u32::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    assign_macro(&mut sim, slot, id)?;
    Ok(0)
}

#[cfg(modern_retail_api)]
fn has_showtooltip(body: &str) -> bool {
    body.lines().any(|line| {
        let line = line.trim_start_matches([' ', '\t']);
        line.strip_prefix("#showtooltip")
            .is_some_and(|rest| rest.is_empty() || rest.starts_with([' ', '\t']))
    })
}

#[cfg(modern_retail_api)]
fn is_macro_action_with_showtooltip(state: &mut LuaState) -> LuaResult<u32> {
    let slot = u32::from_stack(state, 1)?;
    if slot == 0 {
        return Err(runtime_error("action slot must be positive"));
    }
    let result = {
        let sim = borrow_state(state)?;
        macro_at_action_slot(&sim, slot).is_some_and(|entry| has_showtooltip(&entry.body))
    };
    state.push(Val::Bool(result));
    Ok(1)
}

// Inferred label rule: an occupied macro or saved equipment set supplies text.
// Empty names denote unused macro entries in this model.
fn read_action_text(state: &LuaState) -> LuaResult<Option<String>> {
    let slot = match stack_val(state, 1) {
        Val::Num(number) if number >= 0.0 => number as u32,
        _ => return Ok(None),
    };
    let sim = borrow_state(state)?;
    if let Some(crate::lua_api::state_types::CollectionAction::EquipmentSet(id)) =
        sim.action_collections.get(&slot)
    {
        return Ok(sim
            .equipment_manager
            .sets
            .iter()
            .find(|set| set.id == *id)
            .map(|set| set.name.clone()));
    }
    Ok(macro_at_action_slot(&sim, slot).map(|entry| entry.name.clone()))
}

fn uses_action_text(state: &mut LuaState) -> LuaResult<u32> {
    let uses_text = read_action_text(state)?.is_some();
    state.push(Val::Bool(uses_text));
    Ok(1)
}

fn get_action_text(state: &mut LuaState) -> LuaResult<u32> {
    let text = read_action_text(state)?;
    let value = match text {
        Some(name) => create_string(state, &name),
        None => Val::Nil,
    };
    state.push(value);
    Ok(1)
}

pub fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "UsesActionText", uses_action_text)?;
    table_set_rust_fn_static(state, namespace, "GetActionText", get_action_text)?;
    // Stock 3.3.5 `ActionButton.lua` calls the global.
    #[cfg(feature = "client-wrath")]
    table_set_rust_fn_static(state, state.global, "GetActionText", get_action_text)?;
    #[cfg(modern_retail_api)]
    table_set_rust_fn_static(
        state,
        namespace,
        "IsMacroActionWithShowTooltip",
        is_macro_action_with_showtooltip,
    )?;
    #[cfg(not(modern_retail_api))]
    super::mark_namespace_keys_removed(state, namespace, &["IsMacroActionWithShowTooltip"]);
    Ok(())
}
