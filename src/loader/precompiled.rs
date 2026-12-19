//! Precompiled rilua loader helpers.

use crate::lua_api::methods::{
    create_string, extract_frame_id, table_get, table_get_static, table_set, table_set_static,
    val_to_string,
};
use crate::lua_api::script_helpers::{
    ScriptBinding, get_script_binding, protected_call_state, report_handler_error,
};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub fn init(_lua: &mut rilua::Lua) -> crate::Result<()> {
    Ok(())
}

pub fn fire_onload(state: &mut LuaState, frame: Val) -> LuaResult<()> {
    let frame_id = extract_frame_id(state, frame);
    let old_self = set_global_self(state, frame);
    if let Some(frame_id) = frame_id {
        call_intrinsic(state, frame, "OnLoad_Intrinsic", "[OnLoad_Intrinsic] ");
        call_handlers(state, frame_id, frame, "OnLoad", "[OnLoad] ");
        if take_failed_handler(state, frame, "OnLoad") {
            let display = format!(
                "[OnLoad] {}: attempt to call a nil value",
                frame_name(state, frame_id)
            );
            report_handler_error(state, &display, "attempt to call a nil value");
        }
    }
    restore_global_self(state, old_self);
    Ok(())
}

pub fn fire_onshow(state: &mut LuaState, frame: Val) -> LuaResult<()> {
    let frame_id = extract_frame_id(state, frame);
    if let Some(frame_id) = frame_id {
        if !is_ancestor_visible(state, frame_id) {
            return Ok(());
        }
        let old_self = set_global_self(state, frame);
        call_handlers(state, frame_id, frame, "OnShow", "[OnShow] ");
        call_intrinsic(state, frame, "OnShow_Intrinsic", "[OnShow_Intrinsic] ");
        restore_global_self(state, old_self);
    }
    Ok(())
}

fn call_intrinsic(state: &mut LuaState, frame: Val, method: &str, label: &str) {
    let binder = table_get_static(state, Val::Table(state.global), "__wow_bind_xml_method");
    if !matches!(binder, Val::Function(_)) {
        return;
    }
    let method_name = create_string(state, method);
    let intrinsic = match call_protected(state, binder, &[frame, method_name]) {
        Ok(results) => results.into_iter().next().unwrap_or(Val::Nil),
        Err(raw) => {
            report_handler_error(state, &format!("{label}{raw}"), &raw);
            return;
        }
    };
    if !matches!(intrinsic, Val::Function(_)) {
        return;
    }
    if let Err(raw) = call_protected(state, intrinsic, &[frame]) {
        report_handler_error(state, &format!("{label}{raw}"), &raw);
    }
}

fn call_handlers(state: &mut LuaState, frame_id: u64, frame: Val, event: &str, label: &str) {
    for index in 0..=2 {
        let Some(binding) = ScriptBinding::from_index(index) else {
            continue;
        };
        let Some(handler) = get_script_binding(state, frame_id, event, binding) else {
            continue;
        };
        if let Err(raw) = call_protected(state, handler, &[frame]) {
            let display = format!("{label}{}: {raw}", frame_name(state, frame_id));
            report_handler_error(state, &display, &raw);
        }
    }
}

fn call_protected(state: &mut LuaState, func: Val, args: &[Val]) -> Result<Vec<Val>, String> {
    protected_call_state(state, func, args).map_err(|error| {
        val_to_string(state, error)
            .unwrap_or_else(|| format!("script error ({})", error.type_name()))
    })
}

fn take_failed_handler(state: &mut LuaState, frame: Val, event: &str) -> bool {
    let key = format!("__wow_failed_{event}");
    let value = table_get(state, frame, &key);
    if matches!(value, Val::Bool(true)) {
        table_set(state, frame, &key, Val::Nil);
        return true;
    }
    false
}

fn set_global_self(state: &mut LuaState, frame: Val) -> Val {
    let globals = Val::Table(state.global);
    let old_self = table_get_static(state, globals, "self");
    table_set_static(state, globals, "self", frame);
    old_self
}

fn restore_global_self(state: &mut LuaState, old_self: Val) {
    table_set_static(state, Val::Table(state.global), "self", old_self);
}

fn frame_name(state: &LuaState, frame_id: u64) -> String {
    state
        .app_data::<crate::lua_api::WowLuaAppData>()
        .and_then(|app| app.sim_state.try_borrow().ok())
        .and_then(|sim| {
            sim.widgets
                .get(frame_id)
                .and_then(|frame| frame.name.clone())
        })
        .unwrap_or_else(|| "?".to_string())
}

fn is_ancestor_visible(state: &LuaState, frame_id: u64) -> bool {
    state
        .app_data::<crate::lua_api::WowLuaAppData>()
        .and_then(|app| app.sim_state.try_borrow().ok())
        .is_some_and(|sim| sim.widgets.is_ancestor_visible(frame_id))
}
