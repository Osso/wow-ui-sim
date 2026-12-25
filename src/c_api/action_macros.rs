//! Macro action associations; directive recognition is a simulator assumption.
use crate::lua_api::globals::security::resolve_cmd_option;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::SimState;
use crate::lua_api::state_types::MacroInfo;
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};

mod action_info;
#[cfg(modern_retail_api)]
mod known_spell;
mod resolved;
pub(crate) use action_info::macro_action_info;
#[cfg(modern_retail_api)]
pub(crate) use known_spell::find_known_spell;
pub(crate) use resolved::{
    MacroTarget, ResolvedAction, resolve_action, resolve_macro, resolve_macro_action,
    resolve_slot_macro, takes_attack_branch,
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

fn macro_tooltip_directive(body: &str) -> Option<&str> {
    body.lines().find_map(|line| {
        let rest = line.trim_start().strip_prefix("#showtooltip")?;
        rest.starts_with([' ', '\t']).then_some(rest.trim())
    })
}

/// The name that a macro casts or uses now.
///
/// INFERRED: the argument of `#showtooltip` names the action, else the first cast line does.
pub(crate) fn macro_cast_name(body: &str, sim: &SimState) -> Option<String> {
    let options = macro_tooltip_directive(body)
        .filter(|options| !options.is_empty())
        .or_else(|| body.lines().find_map(cast_arguments))?;
    resolve_cmd_option(options, sim).map(|name| name.trim_start_matches('!').to_owned())
}

fn cast_arguments(line: &str) -> Option<&str> {
    let (command, arguments) = line.trim().split_once(char::is_whitespace)?;
    ["/cast", "/spell", "/use"]
        .iter()
        .any(|cast| command.eq_ignore_ascii_case(cast))
        .then_some(arguments.trim())
}

fn macro_tooltip_spell(state: &LuaState, body: &str) -> Option<u32> {
    use crate::lua_api::globals::{combat_verbs, spellbook_data};
    let name = macro_tooltip_directive(body)?;
    let known = combat_verbs::known_rank_by_name(state, name).or_else(|| {
        spellbook_data::find_catalogue_spell(spellbook_data::catalogue_for_lua(state), name)
    });
    if crate::client_profile::ACTIVE.uses_retail_model() {
        // R88h261: an unqualified explicit cast has no rank subtext. The
        // generic name-only search can select the unrelated Fireball Rank 3.
        let subtext = simple_explicit_cast_name(body).map(|_| "");
        known.or_else(|| crate::c_api::c_spell::spell_id_by_name(name, subtext))
    } else {
        known
    }
}

// INFERRED R88h261: only the matching two-line explicit spell macro is
// known to need this projection. Conditional and multi-action macros remain unknown.
fn simple_explicit_cast_name(body: &str) -> Option<&str> {
    let name = macro_tooltip_directive(body)?;
    let mut lines = body.lines().map(str::trim).filter(|line| !line.is_empty());
    let directive = lines.next()?;
    let cast = lines.next()?.strip_prefix("/cast ")?.trim();
    if !directive.starts_with("#showtooltip")
        || !cast.eq_ignore_ascii_case(name)
        || lines.next().is_some()
    {
        return None;
    }
    Some(name)
}

pub(crate) fn simple_explicit_macro_spell(state: &LuaState, body: &str) -> Option<u32> {
    simple_explicit_cast_name(body)?;
    macro_tooltip_spell(state, body)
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
