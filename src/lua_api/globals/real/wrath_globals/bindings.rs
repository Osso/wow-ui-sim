//! Key binding panel of Wrath: rows of the client's Bindings.xml and two binding sets.

use super::{Aliases, Functions};
use crate::lua_api::globals::keybindings::{load_bindings, save_bindings};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) const FUNCTIONS: Functions = &[
    ("GetBinding", get_binding),
    ("GetBindingByKey", get_binding_by_key),
    ("GetCurrentBindingSet", get_current_binding_set),
    ("GetNumBindings", get_num_bindings),
    ("LoadBindings", load_binding_set),
    ("SaveBindings", save_binding_set),
];

pub(super) const ALIASES: Aliases = &[];

/// Values of Blizzard_BindingUI.lua:5-6.
const ACCOUNT: f64 = 1.0;
const CHARACTER: f64 = 2.0;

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

fn get_current_binding_set(state: &mut LuaState) -> LuaResult<u32> {
    let character = borrow_state(state)?.keybindings.has_character_set();
    state.push(Val::Num(if character { CHARACTER } else { ACCOUNT }));
    Ok(1)
}

/// The current set changes when it is saved, not when it is loaded
/// (Blizzard_BindingUI.xml:475-486).
fn save_binding_set(state: &mut LuaState) -> LuaResult<u32> {
    if stack_val(state, 1) == Val::Num(CHARACTER) {
        borrow_state_mut(state)?.keybindings.save_character();
        return Ok(0);
    }
    borrow_state_mut(state)?.keybindings.delete_character();
    save_bindings(state)
}

fn load_binding_set(state: &mut LuaState) -> LuaResult<u32> {
    if stack_val(state, 1) != Val::Num(CHARACTER) {
        return load_bindings(state);
    }
    borrow_state_mut(state)?.keybindings.restore_character();
    fire_named_event_state(state, "UPDATE_BINDINGS", &[]);
    Ok(0)
}
