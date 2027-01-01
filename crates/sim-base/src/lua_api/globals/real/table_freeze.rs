//! Shallow table immutability, independent of rilua's recursive GC freezing.
use super::table_extensions::argument_table;
use rilua::LuaResult;
use rilua::runtime_error;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;

pub fn is_table_frozen(state: &LuaState, table: GcRef<Table>) -> bool {
    state.gc.tables.is_frozen(table) || state.gc.tables.get(table).is_some_and(Table::is_read_only)
}

pub fn ensure_mutable(state: &LuaState, table: GcRef<Table>) -> LuaResult<()> {
    if is_table_frozen(state, table) {
        return Err(runtime_error("attempt to modify a frozen table"));
    }
    Ok(())
}

pub fn insert(state: &mut LuaState) -> LuaResult<u32> {
    ensure_mutable(state, argument_table(state, 1)?)?;
    rilua::stdlib::table::tab_insert(state)
}

pub fn remove(state: &mut LuaState) -> LuaResult<u32> {
    ensure_mutable(state, argument_table(state, 1)?)?;
    rilua::stdlib::table::tab_remove(state)
}
