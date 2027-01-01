//! Value-access fallbacks: `issecurevariable`, `issecretvalue`,
//! `canaccessvalue`, `canaccessallvalues`, `canaccesstable`, plus the
//! per-slot taint-marking helpers.

use rilua::table_security::is_secret_value;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_system::lua_api::globals::security::value_access::canaccessallvalues_fallback;
use sim_system::lua_api::globals::security::value_access::canaccessvalue_fallback;
use sim_system::lua_api::globals::security::value_access::issecretvalue_fallback;
pub(super) use sim_system::lua_api::globals::security::value_access::issecurevalue;
pub(super) use sim_system::lua_api::globals::security::value_access::issecurevariable_override;
pub(super) use sim_system::lua_api::globals::security::value_access::mark_slot_taint;
use std::collections::HashSet;

use super::register_if_missing;
use super::secret_values::table_is_secret;

pub(super) fn register_value_access_fallbacks(lua: &mut rilua::Lua) -> LuaResult<()> {
    register_if_missing(lua, "issecretvalue", issecretvalue_fallback)?;
    register_if_missing(lua, "canaccessvalue", canaccessvalue_fallback)?;
    register_if_missing(lua, "canaccessallvalues", canaccessallvalues_fallback)?;
    register_if_missing(lua, "canaccesstable", canaccesstable_fallback)?;
    Ok(())
}

/// `canaccesstable(t)` returns true only for non-secret tables. On Retail,
/// closure-source taint alone does not make a function secret.
fn canaccesstable_fallback(state: &mut LuaState) -> LuaResult<u32> {
    let value = state.stack_get(state.base);
    let accessible = match value {
        Val::Table(table_ref) => !table_is_secret(state, table_ref, &mut HashSet::new()),
        _ => !is_secret_value(state, value),
    };
    state.push(Val::Bool(accessible));
    Ok(1)
}
