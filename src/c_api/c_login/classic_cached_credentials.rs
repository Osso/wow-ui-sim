//! `C_Login.GetCachedCredentials` of Mists, Era and Anniversary.
//!
//! VERIFIED (R88am, Mists 5.5.4.70631): it reads nothing and returns no value.
//! INFERRED for Era and Anniversary, whose Classic `AccountLogin.lua` is the same file.
//! UNKNOWN native: Game availability and ordinary/secure publication classification.

use crate::c_api::ensure_namespace;
use crate::lua_api::methods::table_set_static;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(super) fn update_registration(state: &mut LuaState, is_glue: bool) -> LuaResult<()> {
    let namespace = match LuaApiMut::get_global_val(state, "C_Login") {
        Val::Table(namespace) => namespace,
        _ if is_glue => ensure_namespace(state, "C_Login")?,
        _ => return Ok(()),
    };

    if is_glue {
        table_set_rust_fn_static(
            state,
            namespace,
            "GetCachedCredentials",
            get_cached_credentials,
        )
    } else {
        table_set_static(
            state,
            Val::Table(namespace),
            "GetCachedCredentials",
            Val::Nil,
        );
        Ok(())
    }
}

fn get_cached_credentials(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}
