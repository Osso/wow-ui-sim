//! `C_Spell.EnableSpellRangeCheck`, `SPELL_RANGE_CHECK_UPDATE` and `C_Spell.SpellHasRange`.
//! Forever SpellDocumentation.lua:62,1034,1129; Retail :38,960,1055; Mists, Era and Anniversary
//! :36,666,740. See `docs/specs/issue13-spell-range.md`.
use crate::c_api::action_range_check::{RangeState, count_call};
use crate::c_api::action_spell_range::{checked_range, default_unit};
use crate::c_api::action_usability::replacement;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

/// INFERRED: on Mists, Era and Anniversary the event follows the rule that is VERIFIED for the action
/// event of Mists (clean room answers 326, A and 328, C). The first check of an entry sends, and a lost
/// check keeps the old range. UNKNOWN on the other clients: there the call stores the first result
/// without an event, and a lost check is out of range.
const FOLLOWS_ACTION_EVENT: bool = matches!(
    ACTIVE,
    ClientProfile::Mists | ClientProfile::Era | ClientProfile::Anniversary
);

pub(super) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, ns, "SpellHasRange", has_range)?;
    table_set_rust_fn_static(state, ns, "EnableSpellRangeCheck", enable)
}

fn has_range(state: &mut LuaState) -> LuaResult<u32> {
    let id = super::read_strict_spell_argument(state, "C_Spell.SpellHasRange")?;
    let sim = borrow_state(state)?;
    let result = id
        .and_then(|id| sim.action_spell_ranges.get(&id))
        .is_some_and(|range| range.has_range_requirements);
    drop(sim);
    state.push(Val::Bool(result));
    Ok(1)
}

/// The check without a named unit. INFERRED: the unit is that of `C_Spell.IsSpellInRange`.
fn observe(state: &mut LuaState, id: u32) -> LuaResult<Option<bool>> {
    let spell = replacement(&*borrow_state(state)?, id);
    let unit = default_unit(state, spell)?;
    Ok(checked_range(&*borrow_state(state)?, spell, unit))
}

/// The registrations are counted by spell ID, also below 0, and go away at exactly 0 (VERIFIED).
fn enable(state: &mut LuaState) -> LuaResult<u32> {
    let Some(id) = super::read_strict_spell_argument(state, "C_Spell.EnableSpellRangeCheck")?
    else {
        return Ok(0);
    };
    let enabled = bool::from_stack(state, 2)?;
    let is_new = !borrow_state(state)?.spell_range_checks.contains_key(&id);
    let first = if is_new && !FOLLOWS_ACTION_EVENT {
        Some(observe(state, id)?)
    } else {
        None
    };
    let mut sim = borrow_state_mut(state)?;
    count_call(&mut sim.spell_range_checks, id, enabled);
    if let (Some(in_range), Some(entry)) = (first, sim.spell_range_checks.get_mut(&id)) {
        entry.update(in_range, false);
    }
    Ok(0)
}

pub(crate) fn tick(state: &mut LuaState) -> LuaResult<()> {
    let updates = take_updates(state)?;
    for (id, update) in updates {
        dispatch_event_now(state, "SPELL_RANGE_CHECK_UPDATE", &update.payload(id))?;
    }
    Ok(())
}

/// One check of each entry in each world update: the spells with an event, and its values.
fn take_updates(state: &mut LuaState) -> LuaResult<Vec<(u32, RangeState)>> {
    let ids: Vec<u32> = borrow_state(state)?
        .spell_range_checks
        .keys()
        .copied()
        .collect();
    let mut updates = Vec::new();
    for id in ids {
        let in_range = observe(state, id)?;
        let update = borrow_state_mut(state)?
            .spell_range_checks
            .get_mut(&id)
            .and_then(|entry| entry.update(in_range, false));
        if let Some(mut update) = update {
            update.in_range &= update.checks_range || FOLLOWS_ACTION_EVENT;
            updates.push((id, update));
        }
    }
    Ok(updates)
}
