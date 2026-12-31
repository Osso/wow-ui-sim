//! Russian name declension (clean-room 548). The client locale is never Russian, so a name has no
//! declined forms and no declension sets.

use super::stdlib_arguments::{coerce_number, usage_error};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

const DECLENSION_SET_ARGUMENT: i32 = 3;

pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "DeclineName", decline_name)?;
    LuaApiMut::register_function(lua, "GetNumDeclensionSets", get_num_declension_sets)
}

fn has_name(state: &LuaState) -> bool {
    matches!(stack_val(state, 1), Val::Str(_) | Val::Num(_))
}

fn decline_name(state: &mut LuaState) -> LuaResult<u32> {
    let usage = if ACTIVE == ClientProfile::WowForever {
        "Usage: local (declinedNames)* = DeclineName(name [, gender], declensionSet [, namePartType])"
    } else {
        "Usage: local (declinedNames)* = DeclineName(name [, gender], declensionSet)"
    };
    if !has_name(state) {
        return Err(usage_error(state, 1, usage));
    }
    let set = stack_val(state, DECLENSION_SET_ARGUMENT);
    if coerce_number(state, set).is_none() {
        return Err(usage_error(state, DECLENSION_SET_ARGUMENT, usage));
    }
    Ok(0)
}

fn get_num_declension_sets(state: &mut LuaState) -> LuaResult<u32> {
    if !has_name(state) {
        let usage = if ACTIVE == ClientProfile::WowForever {
            "Usage: local numDeclensionSets = GetNumDeclensionSets(name [, gender, namePartType])"
        } else {
            "Usage: local numDeclensionSets = GetNumDeclensionSets(name [, gender])"
        };
        return Err(usage_error(state, 1, usage));
    }
    state.push(Val::Num(0.0));
    Ok(1)
}
