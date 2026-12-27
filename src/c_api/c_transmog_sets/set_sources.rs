//! Sources of a set slot, and the sources that the collection marks as new.
// Retail and Forever TransmogSetsDocumentation.lua:14,247; Retail :372, Forever :381. wowless
// lists the three functions for every client except Wrath.
use crate::c_api::helpers::{read_input, register_methods, set_table_array};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_table};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::HashSet;

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_TransmogSets",
        &[
            ("GetSourceIDsForSlot", sources_for_slot),
            ("IsNewSource", new_source),
            ("ClearNewSource", clear_new_source),
        ],
    )
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetNewTransmogSources", supply_new_sources)
}

fn sources_for_slot(state: &mut LuaState) -> LuaResult<u32> {
    let set = i32::from_stack(state, 1)?;
    let slot = i32::from_stack(state, 2)?;
    let sources = borrow_state(state)?
        .transmog_sets
        .slot_sources
        .get(&(set, slot))
        .cloned();
    let Some(sources) = sources else { return Ok(0) };
    let table = create_table(state);
    for (index, source) in sources.into_iter().enumerate() {
        set_table_array(state, table, index as i64 + 1, Val::Num(source as f64));
    }
    state.push(table);
    Ok(1)
}

fn supply_new_sources(state: &mut LuaState) -> LuaResult<u32> {
    let sources: HashSet<i64> = read_input(state)?;
    borrow_state_mut(state)?.transmog_new_sources = sources;
    Ok(0)
}

fn new_source(state: &mut LuaState) -> LuaResult<u32> {
    let source = i64::from_stack(state, 1)?;
    let is_new = borrow_state(state)?.transmog_new_sources.contains(&source);
    state.push(Val::Bool(is_new));
    Ok(1)
}

fn clear_new_source(state: &mut LuaState) -> LuaResult<u32> {
    let source = i64::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .transmog_new_sources
        .remove(&source);
    Ok(0)
}
