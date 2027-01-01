//! PTR and Forever SimpleScriptRegionAPIDocumentation.lua:106–126,596–616 declares the
//! defaults and restrictions. Script dispatch is inferred from SmartNavigation.
use crate::lua_api::frame::methods::forbidden_aspects::ensure_forbidden_aspect_absent;
use crate::lua_api::frame::methods::methods_helpers::{
    can_change_protected_state_for, emit_addon_action_blocked,
};
use crate::lua_api::methods::{borrow_state_mut, create_string, frame_id_from_stack};
use crate::lua_api::script_helpers::dispatch_script_state;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val, runtime_error};

pub(super) fn register(state: &mut LuaState, mt: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, mt, "FocusEnter", |s| {
        dispatch(s, "FocusEnter", "OnEnter", motion)
    })?;
    table_set_rust_fn_static(state, mt, "FocusExit", |s| {
        dispatch(s, "FocusExit", "OnLeave", motion)
    })?;
    table_set_rust_fn_static(state, mt, "MouseDown", |s| {
        dispatch(s, "MouseDown", "OnMouseDown", button)
    })?;
    table_set_rust_fn_static(state, mt, "MouseUp", |s| {
        dispatch(s, "MouseUp", "OnMouseUp", button)
    })
}

fn motion(state: &mut LuaState) -> LuaResult<Val> {
    Ok(Val::Bool(
        Option::<bool>::from_stack(state, 2)?.unwrap_or(true),
    ))
}

fn button(state: &mut LuaState) -> LuaResult<Val> {
    let button = Option::<String>::from_stack(state, 2)?;
    Ok(create_string(
        state,
        button.as_deref().unwrap_or("LeftButton"),
    ))
}

fn dispatch(
    state: &mut LuaState,
    method: &str,
    script: &str,
    argument: fn(&mut LuaState) -> LuaResult<Val>,
) -> LuaResult<u32> {
    for value in &state.stack[state.base..state.top] {
        if rilua::table_security::is_secret_value(state, *value) {
            return Err(runtime_error(format!(
                "{method} does not accept secret arguments"
            )));
        }
    }
    let id = frame_id_from_stack(state, 1)?;
    ensure_forbidden_aspect_absent(state, id, "ScriptedInput")?;
    if !can_change_protected_state_for(state, id) {
        emit_addon_action_blocked(state, id, method);
        return Ok(0);
    }
    let arg = argument(state)?;
    if method == "MouseDown" {
        borrow_state_mut(state)?.raise_frame(id);
    }
    dispatch_script_state(state, id, script, &[arg])?;
    Ok(0)
}
