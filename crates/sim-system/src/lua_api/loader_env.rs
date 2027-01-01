use super::methods::create_string;
use crate::Result;
use crate::lua_api::methods::create_table;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::Val;
use rilua::vm::closure::RustFn;
use rilua::vm::state::LuaState;
use rilua::{Function, LuaApiMut};

/// A generated chunk does the work of the client's native loader, so its stores
/// take the source of the load.
pub fn stamp_load_source(state: &mut LuaState, chunk: &Function) -> Result<()> {
    let Some(source) = rilua::api::stack_taint_origin(state).map(str::to_owned) else {
        return Ok(());
    };
    crate::lua_api::taint::stamp_addon_taint_state(state, chunk, &source)
        .map_err(|error| crate::Error::Other(error.to_string()))
}

pub enum GeneratedChunkArg {
    String(String),
    Number(f64),
    /// A native function. XML regions never call the public `Create*` and `Set*Texture`
    /// methods, so replacing those methods in Lua does not affect XML loading.
    NativeFunction {
        key: &'static str,
        function: RustFn,
    },
}

pub fn create_generated_args_table(
    state: &mut LuaState,
    args: &[GeneratedChunkArg],
) -> Result<Val> {
    let table_ref = state
        .gc
        .alloc_table(rilua::vm::table::Table::with_sizes(args.len(), 1));
    let mut positional_index = 0;
    for arg in args {
        let value = match arg {
            GeneratedChunkArg::String(text) => create_string(state, text),
            GeneratedChunkArg::Number(number) => Val::Num(*number),
            GeneratedChunkArg::NativeFunction { key, function } => {
                table_set_rust_fn_static(state, table_ref, key, *function)
                    .map_err(|error| crate::Error::Other(error.to_string()))?;
                continue;
            }
        };
        positional_index += 1;
        let table = state.gc.tables.get_mut(table_ref).ok_or_else(|| {
            crate::Error::Other("generated XML arguments table is invalid".into())
        })?;
        table
            .raw_set(
                Val::Num(positional_index as f64),
                value,
                &state.gc.string_arena,
            )
            .map_err(|error| crate::Error::Other(error.to_string()))?;
    }
    state.gc.barrier_back(table_ref);
    Ok(Val::Table(table_ref))
}

pub fn create_addon_table(lua: &mut rilua::Lua) -> Result<Val> {
    create_addon_table_state(lua.state_mut())
}

pub fn create_addon_table_state(state: &mut LuaState) -> Result<Val> {
    let table = create_table(state);
    let Val::Table(table_ref) = table else {
        unreachable!("create_table must return a table");
    };
    table_set_rust_fn_static(state, table_ref, "unpack", addon_table_unpack)?;
    Ok(table)
}

fn addon_table_unpack(state: &mut LuaState) -> rilua::LuaResult<u32> {
    let table = state.stack_get(state.base);
    let values = addon_table_values(state, table);
    for value in values {
        state.push(value);
    }
    Ok(4)
}

fn addon_table_values(state: &LuaState, table: Val) -> [Val; 4] {
    let Val::Table(table_ref) = table else {
        return [Val::Nil, Val::Nil, Val::Nil, Val::Nil];
    };
    let Some(table) = state.gc.tables.get(table_ref) else {
        return [Val::Nil, Val::Nil, Val::Nil, Val::Nil];
    };
    let values = table.array_slice();
    [
        values.first().copied().unwrap_or(Val::Nil),
        values.get(1).copied().unwrap_or(Val::Nil),
        values.get(2).copied().unwrap_or(Val::Nil),
        values.get(3).copied().unwrap_or(Val::Nil),
    ]
}
