//! Independent Wardrobe base-set filters, not outfit usable-set filters.
use super::{catalog, filter_index};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

// INFERRED (R88h81): Retail/Forever TransmogSetsDocumentation.lua:95,121,
// Retail :388,403,421,432; Forever :397,412,430,441. Separate menus supply
// separate filter state. All four known filters default to checked.
pub(super) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    for (name, method) in [
        ("GetBaseSetsFilter", get_filter as rilua::RustFn),
        ("SetBaseSetsFilter", set_filter),
        ("IsUsingDefaultBaseSetsFilters", is_default),
        ("SetDefaultBaseSetsFilters", reset),
        (
            "GetFilteredBaseSetsCounts",
            catalog::filtered_base_set_counts,
        ),
        ("IsSetVisible", catalog::is_set_visible),
    ] {
        table_set_rust_fn_static(state, ns, name, method)?;
    }
    Ok(())
}

fn get_filter(state: &mut LuaState) -> LuaResult<u32> {
    let index = filter_index(state)?;
    if !(1..=4).contains(&index) {
        return Ok(0);
    }
    let checked = borrow_state(state)?.transmog_sets.base_filter(index);
    state.push(Val::Bool(checked));
    Ok(1)
}

fn set_filter(state: &mut LuaState) -> LuaResult<u32> {
    let index = filter_index(state)?;
    let Val::Bool(checked) = stack_val(state, 2) else {
        return Err(rilua::runtime_error("SetBaseSetsFilter requires a boolean"));
    };
    if !(1..=4).contains(&index) {
        return Err(rilua::runtime_error("invalid base set filter index"));
    }
    let changed = borrow_state_mut(state)?
        .transmog_sets
        .set_base_filter(index, checked);
    notify_change(state, changed)
}

fn is_default(state: &mut LuaState) -> LuaResult<u32> {
    let default = borrow_state(state)?.transmog_sets.base_filters.is_empty();
    state.push(Val::Bool(default));
    Ok(1)
}

fn reset(state: &mut LuaState) -> LuaResult<u32> {
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let changed = !sim.transmog_sets.base_filters.is_empty();
        sim.transmog_sets.base_filters.clear();
        changed
    };
    notify_change(state, changed)
}

fn notify_change(state: &mut LuaState, changed: bool) -> LuaResult<u32> {
    if changed {
        // The original collection consumer invalidates its provider on this event.
        dispatch_event_now(state, "TRANSMOG_COLLECTION_UPDATED", &[])?;
    }
    Ok(0)
}
