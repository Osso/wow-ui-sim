//! The private fields of a Font object.

use crate::lua_api::methods::table_get_static;
use rilua::Val;
use rilua::vm::state::LuaState;

pub const TEXT_COLOR_KEYS: [&str; 4] = [
    "__textColorR",
    "__textColorG",
    "__textColorB",
    "__textColorA",
];

pub const SHADOW_COLOR_KEYS: [&str; 4] = [
    "__shadowColorR",
    "__shadowColorG",
    "__shadowColorB",
    "__shadowColorA",
];

/// The private fields of a Font. They are the environment of the userdata at
/// slot 0, so that `pairs` does not show them. Nil for another value.
pub fn font_fields(state: &LuaState, font: Val) -> Val {
    let Val::Table(font) = font else {
        return Val::Nil;
    };
    let token = state.gc.tables.get(font).map(|table| table.get_int(0));
    let Some(Val::Userdata(token)) = token else {
        return Val::Nil;
    };
    let fields = state.gc.userdata.get(token).and_then(|token| token.env());
    fields.map_or(Val::Nil, Val::Table)
}

pub fn font_get(state: &mut LuaState, font: Val, key: &'static str) -> Val {
    let fields = font_fields(state, font);
    table_get_static(state, fields, key)
}
