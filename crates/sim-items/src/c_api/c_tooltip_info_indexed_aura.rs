use crate::lua_api::globals::auras::AuraFilter;
use crate::lua_api::methods::val_to_string;
use crate::lua_bridge::stack_val;
use rilua::table_security::unwrap_secret;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub fn authenticate_arguments(state: &LuaState, api_name: &str) -> LuaResult<[Val; 3]> {
    let mut arguments = [Val::Nil; 3];
    for (offset, argument) in arguments.iter_mut().enumerate() {
        let position = offset as i32 + 1;
        *argument = unwrap_secret(state, stack_val(state, position)).map_err(|error| {
            rilua::runtime_error(format!("{api_name}: argument {position}: {error}"))
        })?;
    }
    Ok(arguments)
}

pub fn parse_string(
    state: &LuaState,
    value: Val,
    position: i32,
    api_name: &str,
) -> LuaResult<String> {
    val_to_string(state, value).ok_or_else(|| {
        rilua::runtime_error(format!(
            "{api_name}: argument {position} requires a UTF-8 string"
        ))
    })
}

/// The polarity of the getter goes before the filter: the stock target frames of Mists and Wrath
/// pass `RAID` alone to `SetUnitDebuff`.
pub fn parse_filter(
    state: &LuaState,
    value: Val,
    polarity: AuraFilter,
    api_name: &str,
) -> LuaResult<String> {
    let own = if matches!(polarity, AuraFilter::Harmful) {
        "HARMFUL"
    } else {
        "HELPFUL"
    };
    if value.is_nil() {
        return Ok(own.to_owned());
    }
    let filter = parse_string(state, value, 3, api_name)?;
    Ok(format!("{own}|{filter}"))
}
