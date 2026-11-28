//! Host-supplied guild profession-roster capability.

use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = super::helpers::ensure_namespace(state, "C_TradeSkillUI")?;
    // Retail TradeSkillUIDocumentation.lua:908; Forever :923.
    table_set_rust_fn_static(state, namespace, "IsGuildTradeSkillsEnabled", is_enabled)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetGuildTradeSkillsEnabled", set_enabled)
}

fn is_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.guild_trade_skills_enabled;
    state.push(Val::Bool(enabled));
    Ok(1)
}

fn set_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let Val::Bool(enabled) = stack_val(state, 1) else {
        return Err(runtime_error(
            "A_Admin.SetGuildTradeSkillsEnabled: expected boolean",
        ));
    };
    borrow_state_mut(state)?.guild_trade_skills_enabled = enabled;
    Ok(0)
}
