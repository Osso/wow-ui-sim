//! `table.removemulti(t [, pos [, count]])`, on every client except Wrath (answer 347 part 2a).
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

use super::stdlib_arguments::coerce_number;
use super::table_extensions::{
    argument_table, set_table_value, table_len, table_library, table_value,
};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};

pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    let state = lua.state_mut();
    let table = table_library(state)?;
    table_set_rust_fn_static(state, table, "removemulti", remove_multi)
}

/// Returns the removed values one by one and moves the values after them down.
fn remove_multi(state: &mut LuaState) -> LuaResult<u32> {
    let table = argument_table(state, 1)?;
    let position = optional_integer(state, 2)?;
    let count = optional_integer(state, 3)?.unwrap_or(1);
    let length = table_len(state, table)? as i64;
    if length == 0 {
        return Ok(0);
    }
    let first = position.unwrap_or(length);
    let end = first + count;
    if first < 1 || count < 0 || first > length || end - 1 > length {
        return Err(runtime_error("parameters out of bounds"));
    }
    let removed = (first..end)
        .map(|index| table_value(state, table, index as usize))
        .collect::<LuaResult<Vec<_>>>()?;
    // The last value with a count of 0: the client writes nothing, also to a frozen table.
    if count > 0 || first < length {
        if super::table_freeze::is_table_frozen(state, table) {
            return Err(runtime_error(
                "attempted to perform indexed assignment on a frozen table",
            ));
        }
        close_gap(state, table, end..length + 1, count)?;
    }
    for &value in &removed {
        state.push(value);
    }
    Ok(removed.len() as u32)
}

/// Moves the values at `rest` down by `count` and clears the last `count` places.
fn close_gap(
    state: &mut LuaState,
    table: GcRef<Table>,
    rest: std::ops::Range<i64>,
    count: i64,
) -> LuaResult<()> {
    let end = rest.end;
    for index in rest {
        let value = table_value(state, table, index as usize)?;
        set_table_value(state, table, Val::Num((index - count) as f64), value)?;
    }
    for index in end - count..end {
        set_table_value(state, table, Val::Num(index as f64), Val::Nil)?;
    }
    Ok(())
}

/// A number without its fraction, or None for nil. A numeric string is a number.
fn optional_integer(state: &LuaState, index: i32) -> LuaResult<Option<i64>> {
    let value = stack_val(state, index);
    if value.is_nil() {
        return Ok(None);
    }
    let number = coerce_number(state, value)
        .ok_or_else(|| rilua::stdlib::type_error(state, index as usize - 1, "number"))?;
    if !(f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&number) {
        return Err(runtime_error(format!(
            "integer overflow attempting to store {number:.6}"
        )));
    }
    Ok(Some(number as i64))
}

#[cfg(all(test, not(feature = "client-wrath")))]
#[path = "table_remove_multi_tests.rs"]
mod tests;
