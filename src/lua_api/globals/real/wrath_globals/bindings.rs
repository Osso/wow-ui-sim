//! Key binding panel of Wrath: rows of the client's Bindings.xml and two binding sets.

use super::{Aliases, Functions};
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) const FUNCTIONS: Functions = &[
    ("GetBinding", get_binding),
    ("GetBindingByKey", get_binding_by_key),
    ("GetNumBindings", get_num_bindings),
];

pub(super) const ALIASES: Aliases = &[];

fn get_num_bindings(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.keybindings.declared_rows.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

/// `command, key1, key2`. Other clients have the category as second return.
fn get_binding(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let row = {
        let sim = borrow_state(state)?;
        let bindings = &sim.keybindings;
        let command = usize::try_from(index.saturating_sub(1))
            .ok()
            .and_then(|index| bindings.declared_rows.get(index))
            .map(|row| row.command.clone());
        command.map(|command| {
            let (key1, key2) = bindings.keys_for_action(&command);
            [Some(command), key1, key2]
        })
    };
    let Some(row) = row else {
        return Ok(0);
    };
    for text in row {
        let value = text.map_or(Val::Nil, |text| create_string(state, &text));
        state.push(value);
    }
    Ok(3)
}

/// The command of a key, or nil.
fn get_binding_by_key(state: &mut LuaState) -> LuaResult<u32> {
    let key = String::from_stack(state, 1)?;
    let command = borrow_state(state)?.keybindings.action_for_key(&key);
    let value = if command.is_empty() {
        Val::Nil
    } else {
        create_string(state, &command)
    };
    state.push(value);
    Ok(1)
}
