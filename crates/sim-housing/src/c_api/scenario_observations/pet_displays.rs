//! Observed species display catalog, preserving the supplied display order.
use super::{borrow_state, borrow_state_mut, project, read_input, register_methods};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::c_api::scenario_observations::pet_displays::Display;

pub fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let displays = read_input(state)?;
    borrow_state_mut(state)?.scenario_observations.pet_displays = displays;
    Ok(0)
}

pub fn register(state: &mut LuaState) -> LuaResult<()> {
    // PetJournalInfoDocumentation.lua:28,44,75,275 (Retail and Forever).
    register_methods(
        state,
        "C_PetJournal",
        &[
            ("GetNumDisplays", display_count),
            ("GetDisplayIDByIndex", display_id),
            ("GetDisplayProbabilityByIndex", display_probability),
            ("PetUsesRandomDisplay", uses_random_display),
        ],
    )
}

fn display_count(state: &mut LuaState) -> LuaResult<u32> {
    let species = u32::from_stack(state, 1)?;
    project(state, |o| {
        o.pet_displays
            .species
            .get(&species)
            .map_or(Val::Nil, |row| Val::Num(row.displays.len() as f64))
    })
}

fn display_at(state: &LuaState) -> LuaResult<Option<Display>> {
    let species = u32::from_stack(state, 1)?;
    let index = i64::from_stack(state, 2)?;
    let Some(slot) = usize::try_from(index)
        .ok()
        .and_then(|index| index.checked_sub(1))
    else {
        return Ok(None);
    };
    let sim = borrow_state(state)?;
    Ok(sim
        .scenario_observations
        .pet_displays
        .species
        .get(&species)
        .and_then(|row| row.displays.get(slot))
        .cloned())
}

fn display_id(state: &mut LuaState) -> LuaResult<u32> {
    let value =
        display_at(state)?.map_or(Val::Nil, |display| Val::Num(f64::from(display.display_id)));
    state.push(value);
    Ok(1)
}

fn display_probability(state: &mut LuaState) -> LuaResult<u32> {
    let value = display_at(state)?.map_or(Val::Nil, |display| Val::Num(display.probability));
    state.push(value);
    Ok(1)
}

fn uses_random_display(state: &mut LuaState) -> LuaResult<u32> {
    let species = u32::from_stack(state, 1)?;
    project(state, |o| {
        o.pet_displays
            .species
            .get(&species)
            .map_or(Val::Nil, |row| Val::Bool(row.random_display))
    })
}
