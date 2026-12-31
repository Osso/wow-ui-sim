//! `GetText(token, gender, ordinal)`: the global string of a token.
//!
//! Clean-room answer 642, VERIFIED on Retail, Forever and Mists: gender 3 selects the `_FEMALE`
//! string, the plural rule of the locale selects `_P1` to `_P9`, and the first string of
//! `token_Pn_FEMALE`, `token_Pn`, `token_FEMALE` and `token` wins. Without one the answer is "".
//! INFERRED on Wrath, Era and Anniversary.

use super::stdlib_arguments::{coerce_number, usage_error};
use crate::lua_api::methods::{create_string, table_get, val_to_string};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

const USAGE: &str = "Usage: GetText(\"token\" [, gender, ordinal])";
const FEMALE: i32 = 3;

pub(crate) fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetText", get_text)?;
    Ok(())
}

/// INFERRED: the English rule has the singular without a suffix and one plural form. An absent
/// count (-1) selects no form.
fn plural_suffix(ordinal: i32) -> &'static str {
    if matches!(ordinal, -1 | 1) { "" } else { "_P1" }
}

fn text_keys(token: &str, gender: i32, ordinal: i32) -> Vec<String> {
    let plural = plural_suffix(ordinal);
    let female = if gender == FEMALE { "_FEMALE" } else { "" };
    let mut keys = vec![
        format!("{token}{plural}{female}"),
        format!("{token}{plural}"),
        format!("{token}{female}"),
        token.to_string(),
    ];
    keys.dedup();
    keys
}

fn get_text(state: &mut LuaState) -> LuaResult<u32> {
    let token =
        val_to_string(state, stack_val(state, 1)).ok_or_else(|| usage_error(state, 1, USAGE))?;
    let number = |index, default| {
        coerce_number(state, stack_val(state, index)).map_or(default, |value| value as i32)
    };
    let keys = text_keys(&token, number(2, 0), number(3, -1));
    let globals = Val::Table(state.global);
    let text = keys
        .iter()
        .map(|key| table_get(state, globals, key))
        .find(|value| matches!(value, Val::Str(_)));
    let text = match text {
        Some(text) => text,
        None => create_string(state, ""),
    };
    state.push(text);
    Ok(1)
}
