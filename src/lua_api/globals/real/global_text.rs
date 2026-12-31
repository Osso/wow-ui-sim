//! `GetText(token, gender)`: the global string of a token.
//!
//! INFERRED R88g9 (native evidence pending): the loaded `_G` value is the
//! simulator's global-string store; missing tokens pass through unchanged.
//! INFERRED (player documentation): gender 3 selects the `_FEMALE` string when it exists.
//! UNKNOWN: the effect of the third argument (ordinal); it is ignored.

use crate::lua_api::methods::{create_string, table_get, val_to_string};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(crate) fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetText", get_text)?;
    Ok(())
}

const FEMALE: f64 = 3.0;

fn global_string(state: &mut LuaState, token: &str) -> Val {
    let globals = Val::Table(state.global);
    if matches!(stack_val(state, 2), Val::Num(gender) if gender == FEMALE) {
        let female = table_get(state, globals, &format!("{token}_FEMALE"));
        if !matches!(female, Val::Nil) {
            return female;
        }
    }
    table_get(state, globals, token)
}

fn get_text(state: &mut LuaState) -> LuaResult<u32> {
    let token = stack_val(state, 1);
    let Some(token) = val_to_string(state, token) else {
        state.push(token);
        return Ok(1);
    };
    let resolved = global_string(state, &token);
    if matches!(resolved, Val::Nil) {
        let unresolved = create_string(state, &token);
        state.push(unresolved);
    } else {
        state.push(resolved);
    }
    Ok(1)
}
