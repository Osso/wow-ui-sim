//! Censored chat lines and the names of combat log filters.
//! `ChatInfoDocumentation.lua` declares the same three functions on each client except Wrath,
//! which has none (Mists, Era and Anniversary: lines 217, 292 and 427).

use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    for (name, function) in [
        ("IsChatLineCensored", is_censored as rilua::RustFn),
        ("UncensorChatLine", uncensor),
        ("IsValidCombatFilterName", is_valid_filter_name),
    ] {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetChatLineCensored", set_censored)
}

fn is_censored(state: &mut LuaState) -> LuaResult<u32> {
    let line = i64::from_stack(state, 1)?;
    let censored = borrow_state(state)?.censored_chat_lines.contains(&line);
    state.push(Val::Bool(censored));
    Ok(1)
}

fn uncensor(state: &mut LuaState) -> LuaResult<u32> {
    let line = i64::from_stack(state, 1)?;
    // INFERRED: the explicit reveal applies to the selected line only.
    borrow_state_mut(state)?.censored_chat_lines.remove(&line);
    Ok(0)
}

fn set_censored(state: &mut LuaState) -> LuaResult<u32> {
    let line = i64::from_stack(state, 1)?;
    let censored = bool::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    if censored {
        sim.censored_chat_lines.insert(line);
    } else {
        sim.censored_chat_lines.remove(&line);
    }
    Ok(0)
}

fn is_valid_filter_name(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    // INFERRED: ordinary nonempty single-line labels, no chat markup.
    let valid =
        !name.trim().is_empty() && !name.chars().any(char::is_control) && !name.contains('|');
    state.push(Val::Bool(valid));
    Ok(1)
}
