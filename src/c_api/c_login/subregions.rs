//! Host-supplied subregion choices for the Forever login dropdown.

use crate::c_api::helpers::set_table_array;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_get, val_to_string,
};
use crate::lua_bridge::{TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};

#[derive(Debug, Default)]
pub(crate) struct SubRegions {
    entries: Vec<SubRegion>,
    selected: Option<String>,
}

#[derive(Debug)]
struct SubRegion {
    id: String,
    label: Option<String>,
}

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "GetSubRegions", query_subregions)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetSubRegionDisplayName",
        query_display_name,
    )?;
    table_set_rust_fn_static(state, namespace, "GetCurrentSubRegion", query_selected)?;
    table_set_rust_fn_static(state, namespace, "SetCurrentSubRegion", select_subregion)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetLoginSubRegions", supply_subregions)
}

fn supply_subregions(state: &mut LuaState) -> LuaResult<u32> {
    let Val::Table(input) = stack_val(state, 1) else {
        return Err(runtime_error("A_Admin.SetLoginSubRegions: expected array"));
    };
    let table = state.gc.tables.get(input).expect("live argument table");
    let length = table.len(&state.gc.string_arena);
    let values = (1..=length)
        .map(|index| table.get_int(index as i64))
        .collect::<Vec<_>>();
    let entries = values
        .into_iter()
        .map(|value| read_entry(state, value))
        .collect::<LuaResult<Vec<_>>>()?;
    let mut sim = borrow_state_mut(state)?;
    let regions = &mut sim.login_subregions;
    regions.selected = regions
        .selected
        .take()
        .filter(|id| entries.iter().any(|entry| entry.id == *id));
    regions.entries = entries;
    Ok(0)
}

fn read_entry(state: &mut LuaState, value: Val) -> LuaResult<SubRegion> {
    let id = table_get(state, value, "id");
    let Val::Str(_) = id else {
        return Err(runtime_error(
            "A_Admin.SetLoginSubRegions: expected a string id",
        ));
    };
    let id = val_to_string(state, id)
        .ok_or_else(|| runtime_error("A_Admin.SetLoginSubRegions: invalid string id"))?;
    let label = match table_get(state, value, "label") {
        label @ Val::Str(_) => val_to_string(state, label),
        Val::Nil => None,
        _ => {
            return Err(runtime_error(
                "A_Admin.SetLoginSubRegions: expected a string label",
            ));
        }
    };
    Ok(SubRegion { id, label })
}

fn query_subregions(state: &mut LuaState) -> LuaResult<u32> {
    let ids: Vec<_> = borrow_state(state)?
        .login_subregions
        .entries
        .iter()
        .map(|entry| entry.id.clone())
        .collect();
    let result = create_table(state);
    state.push(result);
    for (index, id) in ids.iter().enumerate() {
        let value = create_string(state, id);
        set_table_array(state, result, index as i64 + 1, value);
    }
    Ok(1)
}

fn query_display_name(state: &mut LuaState) -> LuaResult<u32> {
    let id = val_to_string(state, stack_val(state, 1));
    let sim = borrow_state(state)?;
    let label = id.and_then(|id| {
        let entry = sim
            .login_subregions
            .entries
            .iter()
            .find(|entry| entry.id == id)?;
        entry.label.clone()
    });
    drop(sim);
    push_optional_string(state, label)
}

fn query_selected(state: &mut LuaState) -> LuaResult<u32> {
    let selected = borrow_state(state)?.login_subregions.selected.clone();
    push_optional_string(state, selected)
}

fn select_subregion(state: &mut LuaState) -> LuaResult<u32> {
    let id = val_to_string(state, stack_val(state, 1));
    let mut sim = borrow_state_mut(state)?;
    let regions = &mut sim.login_subregions;
    if let Some(id) = id.filter(|id| regions.entries.iter().any(|entry| entry.id == *id)) {
        regions.selected = Some(id);
    }
    Ok(0)
}

fn push_optional_string(state: &mut LuaState, value: Option<String>) -> LuaResult<u32> {
    let value = value.map_or(Val::Nil, |value| create_string(state, &value));
    state.push(value);
    Ok(1)
}
