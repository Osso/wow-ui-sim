use crate::c_api::helpers::set_table_array;
use crate::lua_api::methods::{borrow_state, create_string, create_table};
use crate::lua_bridge::{FromStack, IntoStack, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaApiMut, LuaResult, Val};

use super::get_binding_by_key;

fn ensure_namespace_table(state: &mut LuaState, namespace: &'static str) -> GcRef<Table> {
    let key = state.gc.intern_string_static(namespace.as_bytes());
    let global = state.global;
    let existing = state
        .gc
        .tables
        .get(global)
        .map(|table| table.get_str(key, &state.gc.string_arena));
    if let Some(Val::Table(table_ref)) = existing {
        return table_ref;
    }

    let table = create_table(state);
    let Val::Table(table_ref) = table else {
        unreachable!("create_table must return a table");
    };
    if let Some(global_table) = state.gc.tables.get_mut(global) {
        let _ = global_table.raw_set(Val::Str(key), table, &state.gc.string_arena);
    }
    state.gc.barrier_back(global);
    table_ref
}

fn get_binding_index(state: &mut LuaState) -> LuaResult<u32> {
    let action = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let index = {
        let sim = borrow_state(state)?;
        sim.keybindings
            .listed_rows()
            .iter()
            .position(|(existing, _)| *existing == action)
            .map(|index| index + 1)
    };
    match index {
        Some(index) => (index as i32).into_stack(state),
        None => {
            state.push(Val::Nil);
            Ok(1)
        }
    }
}

fn get_binding_context_for_action(state: &mut LuaState) -> LuaResult<u32> {
    let action = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let context = {
        let sim = borrow_state(state)?;
        let metadata = sim.keybindings.metadata.get(&action);
        metadata.map_or(0, |metadata| metadata.context)
    };
    i32::from(context).into_stack(state)
}

/// The argument is the row of the binding list.
fn get_custom_binding_type(state: &mut LuaState) -> LuaResult<u32> {
    let index = Option::<i32>::from_stack(state, 1)?.unwrap_or_default();
    let custom_type = {
        let sim = borrow_state(state)?;
        let rows = sim.keybindings.listed_rows();
        let row = usize::try_from(index - 1)
            .ok()
            .and_then(|row| rows.get(row));
        row.and_then(|(command, _)| sim.keybindings.metadata.get(*command)?.custom_type)
    };
    state.push(custom_type.map_or(Val::Nil, |value| Val::Num(f64::from(value))));
    Ok(1)
}

fn get_search_tags_for_action(state: &mut LuaState) -> LuaResult<u32> {
    let action = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let tags = {
        let sim = borrow_state(state)?;
        let metadata = sim.keybindings.metadata.get(&action);
        metadata.map_or_else(Vec::new, |metadata| metadata.search_tags.clone())
    };
    if tags.is_empty() {
        state.push(Val::Nil);
        return Ok(1);
    }
    let table = create_table(state);
    state.push(table);
    for (index, tag) in tags.iter().enumerate() {
        let tag = create_string(state, tag);
        set_table_array(state, table, index as i64 + 1, tag);
    }
    Ok(1)
}

pub(super) fn register_c_keybindings_namespace(lua: &mut rilua::Lua) -> LuaResult<()> {
    let ns = ensure_namespace_table(lua.state_mut(), "C_KeyBindings");
    table_set_rust_fn_static(lua.state_mut(), ns, "GetBindingIndex", get_binding_index)?;
    table_set_rust_fn_static(
        lua.state_mut(),
        ns,
        "GetBindingContextForAction",
        get_binding_context_for_action,
    )?;
    table_set_rust_fn_static(
        lua.state_mut(),
        ns,
        "GetCustomBindingType",
        get_custom_binding_type,
    )?;
    table_set_rust_fn_static(
        lua.state_mut(),
        ns,
        "GetSearchTagsForAction",
        get_search_tags_for_action,
    )?;
    table_set_rust_fn_static(lua.state_mut(), ns, "GetBindingByKey", get_binding_by_key)?;
    crate::c_api::turn_strafe::register(lua.state_mut(), ns)
}
