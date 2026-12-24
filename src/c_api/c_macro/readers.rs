//! `C_Macro.GetMacroName` and `C_Macro.GetSelectedMacroIcon`, which the macro
//! window of each client but Wrath calls when it edits a macro.

use crate::lua_api::globals::real::macro_getters::{macro_at_one_based_id, selected_macro_icon};
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::table_security::unwrap_secret;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val, runtime_error};

const QUESTION_MARK_ICON: u32 = 134400;

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "GetMacroName", get_macro_name)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetSelectedMacroIcon",
        get_selected_macro_icon,
    )
}

fn macro_id(state: &mut LuaState) -> LuaResult<Option<u32>> {
    let value = unwrap_secret(state, crate::lua_bridge::stack_val(state, 1))
        .map_err(|_| runtime_error("C_Macro getter requires an unsigned macro ID"))?;
    let number = match value {
        Val::Num(number) => Some(number),
        Val::Str(handle) => crate::c_api::parse_numeric_string(
            state
                .gc
                .string_arena
                .get(handle)
                .map_or(&[], |text| text.data()),
        ),
        _ => None,
    };
    Ok(number.and_then(|number| {
        (number.is_finite() && number >= 1.0 && number <= f64::from(u32::MAX))
            .then_some(number as u32)
    }))
}

fn get_macro_name(state: &mut LuaState) -> LuaResult<u32> {
    let Some(id) = macro_id(state)? else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let name = {
        let sim = borrow_state(state)?;
        macro_at_one_based_id(&sim.macros, id).map(|row| row.name.clone())
    };
    let value = name.map_or(Val::Nil, |name| create_string(state, &name));
    state.push(value);
    Ok(1)
}

fn get_selected_macro_icon(state: &mut LuaState) -> LuaResult<u32> {
    let Some(id) = macro_id(state)? else {
        state.push(Val::Num(f64::from(QUESTION_MARK_ICON)));
        return Ok(1);
    };
    let icon = {
        let sim = borrow_state(state)?;
        macro_at_one_based_id(&sim.macros, id)
            .and_then(|row| selected_macro_icon(&row.icon))
            .unwrap_or(QUESTION_MARK_ICON)
    };
    state.push(Val::Num(f64::from(icon)));
    Ok(1)
}
