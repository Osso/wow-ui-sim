//! Forever SpellDocumentation.lua:62,1034,1129; Retail :38,960,1055.
use crate::lua_api::SimState;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::globals::targeting_verbs::resolve_unit_snapshot;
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
    let id = super::read_public_spell_identifier_at(state, 1, "C_Spell.SpellHasRange")?;
    let sim = borrow_state(state)?;
    let result = id
        .and_then(|id| sim.action_spell_ranges.get(&id))
        .is_some_and(|range| range.has_range_requirements);
    drop(sim);
    state.push(Val::Bool(result));
    Ok(1)
}

pub(super) fn observe(sim: &SimState, id: u32, unit: &str) -> Option<bool> {
    let range = sim.action_spell_ranges.get(&id)?;
    if !range.has_range_requirements {
        return None;
    }
    let target = resolve_unit_snapshot(sim, unit)?;
    range.in_range_by_guid.get(&target.guid).copied()
}

fn enable(state: &mut LuaState) -> LuaResult<u32> {
    let Some(id) =
        super::read_public_spell_identifier_at(state, 1, "C_Spell.EnableSpellRangeCheck")?
    else {
        return Ok(0);
    };
    let enabled = bool::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    if enabled {
        let current = observe(&sim, id, "target");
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
    let changes = {
        let mut sim = borrow_state_mut(state)?;
        let changes = collect_changes(&sim);
        for &(id, current) in &changes {
            sim.spell_range_checks.get_mut(&id).unwrap().previous = current;
        }
        changes
    };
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

fn collect_changes(sim: &SimState) -> Vec<(u32, Option<bool>)> {
    sim.spell_range_checks
        .iter()
        .filter_map(|(&id, registration)| {
            let current = observe(sim, id, "target");
            (current != registration.previous).then_some((id, current))
        })
        .collect()
}
