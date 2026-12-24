//! Binding actions that name a spell, an item or a macro. Each one calls the
//! function that Blizzard's secure action button or `/use` calls.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{call_function_state_multi, create_string, table_get};
use crate::lua_api::script_helpers::call_error_handler_state;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

/// Whether `action` is `SPELL x`, `ITEM x` or `MACRO x`.
pub(super) fn is_named_action(action: &str) -> bool {
    named_target(action).is_some()
}

fn named_target(action: &str) -> Option<(&str, &str)> {
    action
        .split_once(' ')
        .filter(|(kind, _)| matches!(*kind, "SPELL" | "ITEM" | "MACRO"))
}

/// Cast, use or run the target of a named action.
pub(super) fn run_named_action(lua: &mut rilua::Lua, action: &str) {
    let Some((kind, target)) = named_target(action) else {
        return;
    };
    let state = lua.state_mut();
    let result = match kind {
        "SPELL" => call_with_text(state, "CastSpellByName", target),
        "ITEM" => use_item_by_name(state, target),
        _ => run_macro(state, target),
    };
    if let Err(error) = result {
        call_error_handler_state(state, &error.to_string());
    }
}

/// A binding names an item, so decimal text is never an item ID (INFERRED).
/// `UseItemByName` itself would read it as one.
fn use_item_by_name(state: &mut LuaState, name: &str) -> LuaResult<()> {
    if name.parse::<f64>().is_ok() {
        return Ok(());
    }
    call_with_text(state, item_use_function(), name)
}

/// Wrath publishes item use only as a global.
fn item_use_function() -> &'static str {
    if ACTIVE == ClientProfile::Wrath {
        "UseItemByName"
    } else {
        "C_Item.UseItemByName"
    }
}

fn global_at(state: &mut LuaState, path: &str) -> Val {
    path.split('.')
        .fold(Val::Table(state.global), |table, segment| {
            table_get(state, table, segment)
        })
}

fn call_with_text(state: &mut LuaState, path: &str, text: &str) -> LuaResult<()> {
    let function = global_at(state, path);
    let text = create_string(state, text);
    call_function_state_multi(state, function, &[text])?;
    Ok(())
}

/// The `macro` action of a secure button makes the same call. `RunMacro`
/// resolves a name or an index and checks the caller.
fn run_macro(state: &mut LuaState, reference: &str) -> LuaResult<()> {
    let function = global_at(state, "RunMacro");
    let reference = create_string(state, reference);
    // A macro that a key starts sees this mouse button.
    let button = create_string(state, "LeftButton");
    call_function_state_multi(state, function, &[reference, button])?;
    Ok(())
}
