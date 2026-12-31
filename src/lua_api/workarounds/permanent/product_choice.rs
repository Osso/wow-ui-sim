//! `C_ProductChoice` of Mists, Era and Anniversary: the reward choice of a shop or
//! recruit-a-friend offer.
//!
//! Permanent: the offers belong to a game account on the server, and the simulator has no such
//! account. No offer waits, so each list is empty and no selection is possible.

use crate::c_api::ensure_namespace;
use crate::lua_api::methods::create_table;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(crate) fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    let state = lua.state_mut();
    let product = ensure_namespace(state, "C_ProductChoice")?;
    table_set_rust_fn_static(state, product, "GetChoices", empty_list)?;
    table_set_rust_fn_static(state, product, "GetProducts", empty_list)?;
    table_set_rust_fn_static(state, product, "GetNumSuppressed", get_num_suppressed)?;
    table_set_rust_fn_static(state, product, "MakeSelection", make_selection)?;
    Ok(())
}

fn empty_list(state: &mut LuaState) -> LuaResult<u32> {
    let list = create_table(state);
    state.push(list);
    Ok(1)
}

fn get_num_suppressed(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(0.0));
    Ok(1)
}

fn make_selection(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}
