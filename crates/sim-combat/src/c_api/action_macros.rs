//! Macro action associations; directive recognition is a simulator assumption.
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::LuaResult;
use rilua::Val;
#[cfg(modern_retail_api)]
use rilua::runtime_error;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
pub use sim_base::c_api::action_macros::assign_macro;
pub use sim_base::c_api::action_macros::clear_slot;
pub(crate) use sim_base::c_api::action_macros::macro_at_action_slot;

pub mod action_info;
pub mod mount_spells;
pub mod resolved;
pub(crate) use mount_spells::is_collected_mount_spell;
pub(crate) use resolved::MacroTarget;
pub(crate) use resolved::action_target;
pub(crate) use resolved::resolve_macro;
pub(crate) use resolved::resolve_slot_macro;
pub(crate) use resolved::target_without_macro;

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
