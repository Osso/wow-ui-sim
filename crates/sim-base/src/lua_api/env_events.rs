use super::env_init::record_addon_time;
use super::handler_timing;
use super::state::SimState;
use crate::Result;
use crate::lua_api::methods::frame_ref;
use crate::lua_api::methods::val_to_string;
use crate::lua_api::script_helpers::ScriptDispatchHandler;
use crate::lua_api::script_helpers::ScriptRun;
use crate::lua_api::script_helpers::error_with_traceback;
use crate::lua_api::script_helpers::for_each_dispatch_script;
use crate::lua_api::script_helpers::get_scripts_for_dispatch;
use crate::lua_api::script_helpers::handler_message;
use crate::lua_api::script_helpers::report_handler_error;
use crate::lua_api::script_helpers::run_script_entry_with_report;
use rilua::Val;
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

fn log_widget_handler_timing(
    state: &Rc<RefCell<SimState>>,
    widget_id: u64,
    addon_idx: Option<u16>,
    handler_name: &str,
    duration: Duration,
    source: Option<&str>,
) {
    if !handler_timing::should_log(duration) {
        return;
    }

    let (addon_name, frame_name) = {
        let sim = state.borrow();
        let addon_name = addon_idx
            .and_then(|idx| sim.addons.get(idx as usize))
            .map(|addon| addon.folder_name.clone());
        let frame_name = sim
            .widgets
            .get(widget_id)
            .and_then(|frame| frame.name.clone());
        (addon_name, frame_name)
    };

    handler_timing::log_with_source(
        addon_name.as_deref(),
        handler_name,
        frame_name.as_deref(),
        widget_id,
        duration,
        source,
    );
}

fn widget_handler_source_label(state: &rilua::vm::state::LuaState, handler: Val) -> Option<String> {
    let Val::Function(func_ref) = handler else {
        return None;
    };
    handler_timing::lua_closure_source_label(state, func_ref)
}

fn widget_handler_error_message(
    state: &Rc<RefCell<SimState>>,
    widget_id: u64,
    addon_idx: Option<u16>,
    handler_name: &str,
    source: Option<&str>,
    error: &str,
) -> String {
    let (addon_name, frame_name) = {
        let sim = state.borrow();
        let addon_name = addon_idx
            .and_then(|idx| sim.addons.get(idx as usize))
            .map(|addon| addon.folder_name.clone())
            .unwrap_or_else(|| "__BuiltIn".to_string());
        let frame_name = sim
            .widgets
            .get(widget_id)
            .and_then(|frame| frame.name.clone())
            .unwrap_or_else(|| format!("#{widget_id}"));
        (addon_name, frame_name)
    };

    let mut message = format!("[{handler_name}] frame={frame_name} addon={addon_name}");
    if let Some(source) = source.filter(|source| !source.is_empty()) {
        message.push_str(" source=");
        message.push_str(source);
    }
    message.push_str(": ");
    message.push_str(error);
    message
}

/// Same binding/filter, budget, error and timing policy as fire_script_handler.
/// Active loader callers must not acquire the Lua RefCell again.
pub fn fire_script_handler_state(
    state: &mut rilua::vm::state::LuaState,
    widget_id: u64,
    handler_name: &str,
    extra_args: Vec<Val>,
) -> Result<()> {
    let sim = state
        .app_data::<super::env::WowLuaAppData>()
        .map(|data| Rc::clone(&data.sim_state))
        .ok_or_else(|| crate::Error::Other("missing WowLuaAppData".to_string()))?;
    let addon_idx = sim
        .borrow()
        .widgets
        .get(widget_id)
        .and_then(|frame| frame.owner_addon);
    let handlers = get_scripts_for_dispatch(state, widget_id, handler_name);
    if handlers.is_empty() {
        return Ok(());
    }
    let frame = frame_ref(state, widget_id)?;
    let mut call_args = Vec::with_capacity(extra_args.len() + 1);
    call_args.push(frame);
    call_args.extend(extra_args);
    // The shared host policy clears its owner at return, as before. This active
    // entry point additionally restores the caller's owner after nested loading.
    let previous_addon = sim.borrow().executing_addon_index;
    let result = for_each_dispatch_script(state, &handlers, &call_args, |state, handler| {
        call_widget_handler_state(
            state,
            &sim,
            widget_id,
            addon_idx,
            handler_name,
            handler,
            &call_args,
        );
        Ok(())
    });
    sim.borrow_mut().executing_addon_index = previous_addon;
    Ok(result?)
}

pub fn call_widget_handler_state(
    state: &mut rilua::vm::state::LuaState,
    sim: &Rc<RefCell<SimState>>,
    widget_id: u64,
    addon_idx: Option<u16>,
    handler_name: &str,
    handler: &ScriptDispatchHandler,
    call_args: &[Val],
) -> Val {
    let start = Instant::now();
    sim.borrow_mut().executing_addon_index = addon_idx;
    let event = (handler_name == "OnEvent")
        .then(|| {
            call_args
                .get(1)
                .and_then(|value| val_to_string(state, *value))
        })
        .flatten();
    let run = ScriptRun::limited(widget_id, event.as_deref());
    let results = run_script_entry_with_report(state, run, handler, call_args, |state, error| {
        let raw = handler_message(state, error);
        let text = error_with_traceback(state, error);
        let source = widget_handler_source_label(state, handler.handler);
        let message = widget_handler_error_message(
            sim,
            widget_id,
            addon_idx,
            handler_name,
            source.as_deref(),
            &text,
        );
        report_handler_error(state, &message, &raw);
    });
    let returned = results
        .ok()
        .and_then(|results| results.first().copied())
        .unwrap_or(Val::Nil);
    sim.borrow_mut().executing_addon_index = None;
    let elapsed = start.elapsed();
    record_addon_time(sim, addon_idx, &start);
    let source = widget_handler_source_label(state, handler.handler);
    log_widget_handler_timing(
        sim,
        widget_id,
        addon_idx,
        handler_name,
        elapsed,
        source.as_deref(),
    );
    returned
}
