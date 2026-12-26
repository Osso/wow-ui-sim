//! Forever SpellDocumentation.lua:62,1034,1129; Retail :38,960,1055.
use crate::c_api::action_spell_range::{checked_range, default_unit};
use crate::c_api::action_usability::replacement;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

/// R88h189: one entry per parsed spell ID until the last subscriber releases it.
#[derive(Debug, Clone, Copy)]
pub struct Registration {
    count: usize,
    previous: Option<bool>,
}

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

fn enable(state: &mut LuaState) -> LuaResult<u32> {
    let Some(id) = super::read_strict_spell_argument(state, "C_Spell.EnableSpellRangeCheck")?
    else {
        return Ok(0);
    };
    let enabled = bool::from_stack(state, 2)?;
    let current = if enabled { observe(state, id)? } else { None };
    let mut sim = borrow_state_mut(state)?;
    if enabled {
        let registration = sim.spell_range_checks.entry(id).or_insert(Registration {
            count: 0,
            previous: current,
        });
        registration.count += 1;
    } else if let Some(registration) = sim.spell_range_checks.get_mut(&id) {
        registration.count -= 1;
        if registration.count == 0 {
            sim.spell_range_checks.remove(&id);
        }
    }
    Ok(0)
}

pub(crate) fn tick(state: &mut LuaState) -> LuaResult<()> {
    let changes = take_changes(state)?;
    for (id, current) in changes {
        dispatch_event_now(
            state,
            "SPELL_RANGE_CHECK_UPDATE",
            &[
                Val::Num(id.into()),
                Val::Bool(current.unwrap_or(false)),
                Val::Bool(current.is_some()),
            ],
        )?;
    }
    Ok(())
}

/// The spells whose check changed since the last update, with the new result.
fn take_changes(state: &mut LuaState) -> LuaResult<Vec<(u32, Option<bool>)>> {
    let ids: Vec<u32> = borrow_state(state)?
        .spell_range_checks
        .keys()
        .copied()
        .collect();
    let mut changes = Vec::new();
    for id in ids {
        let current = observe(state, id)?;
        if let Some(registration) = borrow_state_mut(state)?.spell_range_checks.get_mut(&id)
            && registration.previous != current
        {
            registration.previous = current;
            changes.push((id, current));
        }
    }
    Ok(changes)
}
