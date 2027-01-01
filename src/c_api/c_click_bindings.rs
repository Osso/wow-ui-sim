//! Per-environment click-binding profile used by secure unit interactions.

use crate::c_api::helpers::ensure_namespace;
use crate::lua_api::globals::{combat_verbs, real::protected_globals};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};
pub use sim_base::c_api::c_click_bindings::ClickBindingInfo;
use sim_system::c_api::c_click_bindings::TYPE_SPELL;
use sim_system::c_api::c_click_bindings::has_modeled_click_execution;
use sim_system::c_api::c_click_bindings::lookup_by_key;
use sim_system::c_api::c_click_bindings::register_profile;
use sim_system::c_api::c_click_bindings::register_tutorial;
use sim_system::c_api::c_click_bindings::reset_profile;

pub(crate) fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    let state = lua.state_mut();
    reset_profile(state)?;
    register_profile(state)?;
    if has_modeled_click_execution() {
        register_tutorial(state)?;
        // Retail/Forever ClickBindingsDocumentation.lua:26–36.
        let namespace = ensure_namespace(state, "C_ClickBindings")?;
        table_set_rust_fn_static(state, namespace, "ExecuteBinding", execute_binding)?;
    }
    Ok(())
}

fn execute_binding(state: &mut LuaState) -> LuaResult<u32> {
    if protected_globals::refuse_tainted_caller(state)? {
        return Ok(0);
    }
    let unit = String::from_stack(state, 1)?;
    let button = rilua::table_security::unwrap_secret(state, stack_val(state, 2))?;
    let modifiers = rilua::table_security::unwrap_secret(state, stack_val(state, 3))?;
    let (Val::Str(button), Val::Num(modifiers)) = (button, modifiers) else {
        return Err(runtime_error(
            "C_ClickBindings.ExecuteBinding: expected button and modifiers",
        ));
    };
    if let Some((TYPE_SPELL, id)) = lookup_by_key(state, button, modifiers)?
        && id == f64::from(id as u32)
    {
        combat_verbs::execute_spell_on_unit(state, id as u32, &unit)?;
    }
    Ok(0)
}
