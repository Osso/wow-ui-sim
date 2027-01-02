//! `hooksecurefunc([table,] "function", hookfunc)`.

use rilua::stdlib::taint::set_closure_taint;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::loader::stack_taint::with_secure_stack;
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;

use super::hook_forbidden::is_forbidden_hook;
use super::value_access::{named_view_target, set_slot_taint, variable_taint};
use crate::lua_api::env_init::hooked_function::hooked_function;
use crate::lua_api::methods::{table_get_static, val_to_string};
use crate::lua_api::taint::current_stack_taint;
use crate::lua_bridge::stack_val;

pub(super) fn hooksecurefunc(state: &mut LuaState) -> LuaResult<u32> {
    // Before the read of the original, which can have a tag.
    let installer = current_stack_taint(state);
    let (object, key, hook) = hook_arguments(state)?;
    let original = state.gettable(object, key)?;
    if !matches!(original, Val::Function(_)) {
        return Err(hook_error(state, key, "is not a function"));
    }
    if is_forbidden_hook(state, original) {
        return Err(hook_error(state, key, "is forbidden for hooking"));
    }
    if is_load_addon(state, object, key) {
        return Ok(0);
    }
    let replacement = hooked_function(state, original, hook, installer.as_deref());
    with_secure_stack(state, |state| {
        store_hooked_function(state, object, key, replacement)
    })?;
    Ok(0)
}

/// The table, the key and the hook. Without a table, the key is one of `_G`.
fn hook_arguments(state: &LuaState) -> LuaResult<(Val, Val, Val)> {
    let arguments = [1, 2, 3].map(|index| stack_val(state, index));
    match arguments {
        [key @ Val::Str(_), hook @ Val::Function(_), Val::Nil] => {
            Ok((Val::Table(state.global), key, hook))
        }
        [
            object @ Val::Table(_),
            key @ Val::Str(_),
            hook @ Val::Function(_),
        ] => Ok((object, key, hook)),
        _ => Err(plain_usage_error(
            state,
            r#"Usage: hooksecurefunc([table,] "function", hookfunc)"#,
        )),
    }
}

fn hook_error(state: &LuaState, key: Val, reason: &str) -> rilua::LuaError {
    let key = val_to_string(state, key).unwrap_or_default();
    plain_usage_error(state, &format!("hooksecurefunc(): {key} {reason}"))
}

/// Simulator policy: `C_AddOns.LoadAddOn` stays without hooks, without an error.
fn is_load_addon(state: &mut LuaState, object: Val, key: Val) -> bool {
    let addons = table_get_static(state, Val::Table(state.global), "C_AddOns");
    object == addons && val_to_string(state, key).as_deref() == Some("LoadAddOn")
}

/// A hook keeps the tag of the key that it replaces; this store is secure and would clear it.
/// A named view stores into its frame, which holds the tags.
fn store_hooked_function(
    state: &mut LuaState,
    object: Val,
    key: Val,
    replacement: Val,
) -> LuaResult<()> {
    let Val::Table(object) = object else {
        return Ok(());
    };
    let target = named_view_target(state, object).unwrap_or(object);
    let source = variable_taint(state, target, key);
    state.settable(Val::Table(target), key, replacement)?;
    if let (Some(source), Val::Function(closure)) = (source, replacement) {
        set_closure_taint(state, closure, Some(&source))?;
        set_slot_taint(state, target, key, &source);
    }
    Ok(())
}
