//! Numeric-secret spell/mount selectors and independent NeverSecret options.
//! Public presentation and secret identity are explicit simulator output policy.

use super::c_spell::{read_public_spell_identifier_at, read_spell_identifier_value};
use crate::lua_api::methods::{table_get_static, table_set_static};
use crate::lua_bridge::stack_val;
use rilua::table_security::{
    SecretPayloadKind, inspect_host_secret_number, is_secret_value, secret_payload_kind,
    wrap_host_secret_number,
};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub fn read_spell_selector(state: &LuaState, api_name: &str) -> LuaResult<Option<u32>> {
    let value = stack_val(state, 1);
    let mainline = cfg!(any(feature = "profile-retail", feature = "client-ptr"));
    if mainline && secret_payload_kind(state, value) == Some(SecretPayloadKind::Number) {
        return inspect_host_secret_number(state, value, |number| {
            let id = number as u32;
            if f64::from(id) != number {
                return Err(rilua::runtime_error(format!(
                    "{api_name}: argument 1 must be a finite integral u32 number"
                )));
            }
            read_spell_identifier_value(state, Val::Num(number))
        });
    }
    read_public_spell_identifier_at(state, 1, api_name)
}

pub fn wrap_tooltip_identity(state: &mut LuaState, tooltip: Val) {
    for field in ["id", "spellID"] {
        if let Val::Num(id) = table_get_static(state, tooltip, field) {
            let identity = wrap_host_secret_number(state, id);
            table_set_static(state, tooltip, field, identity);
        }
    }
}

pub fn reject_secret_options(
    state: &LuaState,
    api_name: &str,
    last_optional: i32,
) -> LuaResult<()> {
    // All documented optionals stay NeverSecret before alias/model lookup.
    for index in 2..=last_optional {
        if is_secret_value(state, stack_val(state, index)) {
            return Err(rilua::runtime_error(format!(
                "{api_name}: argument {index} rejects secret values under NeverSecret policy"
            )));
        }
    }
    Ok(())
}
