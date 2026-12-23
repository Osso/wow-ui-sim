//! Macro readers of the Wrath macro panel, over the shared macro records.

use super::{Aliases, Functions, flag};
use crate::lua_api::globals::real::macro_getters::{
    get_macro_body, get_num_macros, macro_argument,
};
use crate::lua_api::globals::real::wrath_spellbook::macro_icons;
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_api::state_types::CursorInfo;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) const FUNCTIONS: Functions = &[
    ("CursorHasMacro", cursor_has_macro),
    ("GetMacroBody", get_macro_body),
    ("GetMacroIconInfo", get_macro_icon_info),
    ("GetMacroInfo", get_macro_info),
    ("GetNumMacroIcons", get_num_macro_icons),
    ("GetNumMacros", get_num_macros),
];

pub(super) const ALIASES: Aliases = &[];

/// `name, icon path, body`.
fn get_macro_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(row) = macro_argument(state)? else {
        return Ok(0);
    };
    let icon = if row.icon.contains('\\') {
        row.icon
    } else {
        format!("Interface\\Icons\\{}", row.icon)
    };
    for text in [&row.name, &icon, &row.body] {
        let value = create_string(state, text);
        state.push(value);
    }
    Ok(3)
}

fn get_num_macro_icons(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(macro_icons().len() as f64));
    Ok(1)
}

fn get_macro_icon_info(state: &mut LuaState) -> LuaResult<u32> {
    let icon = match stack_val(state, 1) {
        Val::Num(index) => icon_at(index).map(|icon| create_string(state, icon)),
        _ => None,
    };
    state.push(icon.unwrap_or(Val::Nil));
    Ok(1)
}

/// The icon at a one-based index of the picker.
pub(crate) fn icon_at(index: f64) -> Option<&'static str> {
    let index = (index as usize).checked_sub(1)?;
    macro_icons().get(index).map(String::as_str)
}

fn cursor_has_macro(state: &mut LuaState) -> LuaResult<u32> {
    let has_macro = matches!(
        borrow_state(state)?.cursor_item,
        Some(CursorInfo::Macro { .. })
    );
    state.push(flag(has_macro));
    Ok(1)
}
