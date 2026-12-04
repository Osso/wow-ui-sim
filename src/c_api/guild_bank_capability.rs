//! Retail `GuildBankDocumentation.lua:11` declares the realm capability query.

use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let ns = super::ensure_namespace(state, "C_GuildBank")?;
    table_set_rust_fn_static(state, ns, "IsGuildBankEnabled", is_enabled)
}

fn is_enabled(state: &mut LuaState) -> LuaResult<u32> {
    // A successful modeled banker interaction establishes service capability.
    let enabled = borrow_state(state)?.guild_bank_service_available;
    state.push(Val::Bool(enabled));
    Ok(1)
}
