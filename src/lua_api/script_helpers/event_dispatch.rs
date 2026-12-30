use super::{
    ScriptDispatchHandler, ScriptHandlerLookup, ScriptRun, call_error_handler_state,
    error_with_traceback, get_scripts_for_dispatch, handler_message, registry_table,
    report_handler_error, run_script_entry_reporting, run_script_entry_with_report, table_get_str,
};
use crate::c_api::on_update_modes::OnUpdateMode;
use crate::lua_api::handler_timing;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, frame_ref, val_to_string,
};
use rilua::Val;
use rilua::vm::closure::Closure;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::string::LuaString;
use rilua::vm::table::Table;
use rustc_hash::FxHashSet;
use std::borrow::Cow;
use std::collections::HashSet;
use std::time::Instant;

const BUILTIN_ADDON_NAME: &str = "__BuiltIn";
const ON_UPDATE_MODE_KEY: &str = "__onUpdateMode";

/// Get event listeners in registration order from rilua's registry.
pub fn get_event_listeners(state: &mut LuaState, event: &str) -> Vec<u64> {
    let mut result = Vec::new();
    let mut seen = HashSet::new();
    collect_individual_listeners(state, event, &mut result, &mut seen);
    if crate::event::valid_events::reaches_all_events_frames(event) {
        collect_all_event_listeners(state, &mut result, &mut seen);
    }
    collect_widget_registry_listeners(state, event, &mut result, &mut seen);
    result
}

/// W21: the event-specific bucket comes last. INFERRED: enumerate the
/// all-event list first and preserve a second explicit registration.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn registered_frame_ids(state: &mut LuaState, event: &str) -> Vec<u64> {
    let mut result = Vec::new();
    let mut seen = HashSet::new();
    collect_all_event_listeners(state, &mut result, &mut seen);
    collect_individual_listeners(state, event, &mut result, &mut seen);
    collect_widget_registry_listeners(state, event, &mut result, &mut seen);
    result
}

pub(crate) fn event_matches_unit_filter(
    state: &LuaState,
    widget_id: u64,
    event_name: &str,
    args: &[Val],
) -> rilua::LuaResult<bool> {
    let sim = borrow_state(state)?;
    let filter = sim
        .widgets
        .get(widget_id)
        .and_then(|frame| frame.registered_unit_events.get(event_name));
    // INFERRED (R88aj): no stored filter, including a zero-unit
    // RegisterUnitEvent, delivers the event for every unit.
    let Some(units) = filter else {
        return Ok(true);
    };
    let Some(unit) = args.first().and_then(|value| val_to_string(state, *value)) else {
        return Ok(false);
    };
    Ok(units.contains(&unit))
}

pub fn fire_named_event_state(state: &mut LuaState, event_name: &str, args: &[Val]) {
    let taints = crate::lua_api::taint::clear_active_stack_taint(state);
    let saved_top = state.top;
    for value in args {
        state.push(*value);
    }
    for widget_id in get_event_listeners(state, event_name) {
        if let Err(error) = dispatch_named_event_handlers(state, widget_id, event_name, args) {
            call_error_handler_state(state, &error.to_string());
            break;
        }
    }
    state.top = saved_top;
    crate::lua_api::taint::restore_active_stack_taint(state, taints);
}

/// Dispatch one frame's filtered precall, normal and postcall event scripts.
/// Per-frame callbacks have their own unit filters and are dispatched separately.
pub(crate) fn dispatch_named_event_handlers(
    state: &mut LuaState,
    widget_id: u64,
    event_name: &str,
    args: &[Val],
) -> rilua::LuaResult<()> {
    if !event_matches_unit_filter(state, widget_id, event_name, args)? {
        return Ok(());
    }
    let handlers = get_scripts_for_dispatch(state, widget_id, "OnEvent");
    if handlers.is_empty() {
        super::report_failed_handler_if_marked(state, widget_id, "OnEvent");
        return Ok(());
    }
    let Ok(frame) = frame_ref(state, widget_id) else {
        return Ok(());
    };
    let call_args = build_event_arguments(state, frame, event_name, args);
    super::for_each_dispatch_script(state, &handlers, &call_args, |state, handler| {
        let run = ScriptRun::limited(widget_id, Some(event_name));
        let _ = run_script_entry_reporting(state, run, handler, &call_args);
        Ok(())
    })
}

fn build_event_arguments(state: &mut LuaState, frame: Val, event: &str, args: &[Val]) -> Vec<Val> {
    let mut call_args = Vec::with_capacity(args.len() + 2);
    call_args.push(frame);
    call_args.push(create_string(state, event));
    call_args.extend_from_slice(args);
    call_args
}

fn collect_individual_listeners(
    state: &mut LuaState,
    event: &str,
    result: &mut Vec<u64>,
    seen: &mut HashSet<u64>,
) {
    let event_tbl = resolve_event_subtable(state, "__event_individual", event);
    let Some(tbl) = event_tbl.and_then(|r| state.gc.tables.get(r)) else {
        return;
    };
    let slice = tbl.array_slice();
    for val in slice {
        if let Val::Num(id) = val {
            let id = *id as u64;
            result.push(id);
            seen.insert(id);
        }
    }
}

fn collect_all_event_listeners(
    state: &mut LuaState,
    result: &mut Vec<u64>,
    seen: &mut HashSet<u64>,
) {
    let Some(all_ref) = registry_table(state, "__event_all") else {
        return;
    };
    let Some(all) = state.gc.tables.get(all_ref) else {
        return;
    };
    let slice = all.array_slice();
    for val in slice {
        if let Val::Num(id) = val {
            let id = *id as u64;
            if seen.insert(id) {
                result.push(id);
            }
        }
    }
}

fn collect_widget_registry_listeners(
    state: &LuaState,
    event: &str,
    result: &mut Vec<u64>,
    seen: &mut HashSet<u64>,
) {
    use crate::lua_api::env::WowLuaAppData;

    let Some(app) = state.app_data::<WowLuaAppData>() else {
        return;
    };
    let Ok(sim) = app.sim_state.try_borrow() else {
        return;
    };
    for id in sim.widgets.get_event_listeners(event) {
        if seen.insert(id) {
            result.push(id);
        }
    }
}

fn resolve_event_subtable(
    state: &mut LuaState,
    registry_key: &'static str,
    event: &str,
) -> Option<GcRef<Table>> {
    let container_ref = registry_table(state, registry_key)?;
    match table_get_str(state, container_ref, event) {
        Val::Table(t) => Some(t),
        _ => None,
    }
}

pub(crate) fn dispatch_script_state(
    state: &mut LuaState,
    widget_id: u64,
    handler_name: &str,
    extra_args: &[Val],
) -> rilua::LuaResult<()> {
    let handlers = get_scripts_for_dispatch(state, widget_id, handler_name);
    if handlers.is_empty() {
        return Ok(());
    }

    let frame_val = frame_ref(state, widget_id)?;
    let mut args = vec![frame_val];
    args.extend_from_slice(extra_args);
    super::for_each_dispatch_script(state, &handlers, &args, |state, handler| {
        dispatch_script_handler(state, widget_id, handler, &args);
        Ok(())
    })
}

fn dispatch_script_handler(
    state: &mut LuaState,
    widget_id: u64,
    handler: &ScriptDispatchHandler,
    args: &[Val],
) {
    let owner_addon = handler_owner_addon(state, widget_id);
    let previous_addon = replace_executing_addon(state, owner_addon);
    let _ = run_script_entry_reporting(state, ScriptRun::limited(widget_id, None), handler, args);
    replace_executing_addon(state, previous_addon);
}

/// The pass before the walk: which frames with a handler qualify by mode and visibility.
/// Returns them in walk order.
pub fn settle_on_update_frames(lua: &mut LuaState) -> rilua::LuaResult<Vec<u64>> {
    let mode_key = lua.gc.intern_string_static(ON_UPDATE_MODE_KEY.as_bytes());
    let frame_ids: Vec<u64> = borrow_state(lua)?.on_update_frames.iter().collect();
    let mut qualified = FxHashSet::default();
    for frame_id in frame_ids {
        let frame = frame_ref(lua, frame_id)?;
        let mode = on_update_mode_of(lua, frame, mode_key)?;
        if qualifies_for_on_update(lua, frame_id, mode) {
            qualified.insert(frame_id);
        }
    }
    let mut sim = borrow_state_mut(lua)?;
    let sim = &mut *sim;
    let widgets = &sim.widgets;
    Ok(sim
        .on_update_frames
        .settle(&qualified, |id| widgets.get(id).and_then(|f| f.parent_id)))
}

/// Dispatch OnUpdate handlers of the settled frames via rilua. A frame that an earlier handler
/// hides still runs; one whose handler is gone does not (VERIFIED: clean-room answer 513).
///
/// This is the rilua equivalent of `on_update::fire`. It iterates the
/// `__on_update_scripts` registry table and calls each handler with
/// `(frame, elapsed)` arguments.
///
/// Callers should pause GC before calling this and step GC after.
pub fn dispatch_on_update(
    lua: &mut LuaState,
    frame_ids: &[u64],
    elapsed: f64,
) -> rilua::LuaResult<()> {
    let elapsed_val = Val::Num(elapsed);
    let mode_key = lua.gc.intern_string_static(ON_UPDATE_MODE_KEY.as_bytes());
    let mut lookup = ScriptHandlerLookup::new(lua, "OnUpdate");
    for &frame_id in frame_ids {
        let state = &mut *lua;
        let frame_val = frame_ref(state, frame_id)?;
        let handlers = lookup.handlers(state, frame_id);
        if handlers.is_empty() {
            super::report_failed_handler_if_marked(state, frame_id, "OnUpdate");
            continue;
        };
        if on_update_mode_of(lua, frame_val, mode_key)?.is_one_shot() {
            disable_on_update_mode(&mut *lua, frame_id)?;
        }
        call_update_bindings(lua, frame_id, frame_val, elapsed_val, &handlers)?;
    }
    Ok(())
}

/// `OnUpdate` of an animation group or an animation. It has no update mode and
/// no visibility test.
pub(crate) fn dispatch_animation_on_update(
    lua: &mut LuaState,
    object_id: u64,
    elapsed: f64,
) -> rilua::LuaResult<()> {
    let object = frame_ref(lua, object_id)?;
    let handlers = get_scripts_for_dispatch(lua, object_id, "OnUpdate");
    if handlers.is_empty() {
        super::report_failed_handler_if_marked(lua, object_id, "OnUpdate");
    }
    call_update_bindings(lua, object_id, object, Val::Num(elapsed), &handlers)
}

fn call_update_bindings(
    lua: &mut LuaState,
    frame_id: u64,
    frame: Val,
    elapsed: Val,
    handlers: &[ScriptDispatchHandler],
) -> rilua::LuaResult<()> {
    super::for_each_dispatch_script(lua, handlers, &[frame, elapsed], |lua, handler| {
        if let Val::Function(func_ref) = handler.handler {
            dispatch_on_update_handler(lua, frame_id, frame, elapsed, func_ref, handler);
        }
        Ok(())
    })
}

fn qualifies_for_on_update(state: &mut LuaState, frame_id: u64, mode: OnUpdateMode) -> bool {
    if mode == OnUpdateMode::Disabled {
        return false;
    }
    if !mode.requires_visibility() {
        return true;
    }
    borrow_state(state)
        .map(|sim| sim.widgets.is_ancestor_visible(frame_id))
        .unwrap_or(false)
}

fn on_update_mode_of(
    state: &LuaState,
    frame: Val,
    mode_key: GcRef<LuaString>,
) -> rilua::LuaResult<OnUpdateMode> {
    let stored = match frame {
        Val::Table(table) => state
            .gc
            .tables
            .get(table)
            .map_or(Val::Nil, |t| t.get_str(mode_key, &state.gc.string_arena)),
        _ => Val::Nil,
    };
    OnUpdateMode::from_stored_value(stored)
}

fn disable_on_update_mode(state: &mut LuaState, frame_id: u64) -> rilua::LuaResult<()> {
    let frame = frame_ref(state, frame_id)?;
    crate::lua_api::methods::table_set_static(
        state,
        frame,
        ON_UPDATE_MODE_KEY,
        OnUpdateMode::Disabled.value(),
    );
    Ok(())
}

fn dispatch_on_update_handler(
    lua: &mut LuaState,
    frame_id: u64,
    frame_val: Val,
    elapsed_val: Val,
    func_ref: GcRef<Closure>,
    handler: &ScriptDispatchHandler,
) {
    let owner_addon = handler_owner_addon(&*lua, frame_id);
    let start = Instant::now();
    let previous_addon = replace_executing_addon(&*lua, owner_addon);
    let args = [frame_val, elapsed_val];
    let run = ScriptRun::limited(frame_id, None);
    let _ = run_script_entry_with_report(lua, run, handler, &args, |lua, error| {
        // Names and sources are only needed for the report, so they are
        // resolved here instead of for every handler call.
        let raw = handler_message(lua, error);
        let text = error_with_traceback(lua, error);
        let registered_source =
            super::get_script_source_binding(lua, frame_id, "OnUpdate", handler.binding);
        let source = registered_source.or_else(|| handler_error_source_label(lua, func_ref));
        let (addon_name, frame_name) = handler_names(lua, frame_id, owner_addon);
        let message = handler_error_message(
            "OnUpdate",
            frame_id,
            frame_name.as_deref(),
            addon_name.as_deref(),
            source.as_deref(),
            &text,
        );
        report_handler_error(lua, &message, &raw);
    });
    replace_executing_addon(&*lua, previous_addon);
    let elapsed = start.elapsed();
    record_frame_timing(&*lua, owner_addon, &start);
    if handler_timing::should_log(elapsed) {
        let (addon_name, frame_name) = handler_names(&*lua, frame_id, owner_addon);
        log_dispatched_handler(
            &*lua,
            func_ref,
            addon_name.as_deref(),
            "OnUpdate",
            frame_name.as_deref(),
            frame_id,
            elapsed,
        );
    }
}

fn handler_error_message(
    handler_name: &str,
    frame_id: u64,
    frame_name: Option<&str>,
    addon_name: Option<&str>,
    source: Option<&str>,
    error: &str,
) -> String {
    let frame = handler_frame_label(frame_name, frame_id);
    let addon = addon_name.unwrap_or(BUILTIN_ADDON_NAME);
    let mut message = format!("[{handler_name}] frame={frame} addon={addon}");
    if let Some(source) = source.filter(|source| !source.is_empty()) {
        message.push_str(" source=");
        message.push_str(source);
    }
    message.push_str(": ");
    message.push_str(error);
    message
}

fn handler_frame_label(frame_name: Option<&str>, frame_id: u64) -> Cow<'_, str> {
    match frame_name {
        Some(name) if !name.is_empty() => Cow::Borrowed(name),
        _ => Cow::Owned(format!("#{frame_id}")),
    }
}

fn handler_owner_addon(state: &LuaState, frame_id: u64) -> Option<u16> {
    use crate::lua_api::env::WowLuaAppData;

    let sim = state
        .app_data::<WowLuaAppData>()?
        .sim_state
        .try_borrow()
        .ok()?;
    sim.widgets
        .get(frame_id)
        .and_then(|frame| frame.owner_addon)
}

/// Owner addon folder name and frame name, for error and timing reports.
fn handler_names(
    state: &LuaState,
    frame_id: u64,
    owner_addon: Option<u16>,
) -> (Option<String>, Option<String>) {
    use crate::lua_api::env::WowLuaAppData;

    let Some(app) = state.app_data::<WowLuaAppData>() else {
        return (None, None);
    };
    let Ok(sim) = app.sim_state.try_borrow() else {
        return (None, None);
    };
    let addon_name = owner_addon
        .and_then(|idx| sim.addons.get(idx as usize))
        .map(|addon| addon.folder_name.clone());
    let frame_name = sim
        .widgets
        .get(frame_id)
        .and_then(|frame| frame.name.clone());
    (addon_name, frame_name)
}

fn replace_executing_addon(state: &LuaState, owner_addon: Option<u16>) -> Option<u16> {
    use crate::lua_api::env::WowLuaAppData;

    let Some(app) = state.app_data::<WowLuaAppData>() else {
        return None;
    };
    let Ok(mut sim) = app.sim_state.try_borrow_mut() else {
        return None;
    };
    let previous_addon = sim.executing_addon_index;
    sim.executing_addon_index = owner_addon;
    previous_addon
}

fn log_dispatched_handler(
    state: &LuaState,
    func_ref: GcRef<Closure>,
    addon_name: Option<&str>,
    handler_name: &str,
    frame_name: Option<&str>,
    frame_id: u64,
    elapsed: std::time::Duration,
) {
    if !handler_timing::should_log(elapsed) {
        return;
    }

    let source = handler_source_label(state, func_ref);
    handler_timing::log_with_source(
        addon_name,
        handler_name,
        frame_name,
        frame_id,
        elapsed,
        source.as_deref(),
    );
}

fn handler_source_label(state: &LuaState, func_ref: GcRef<Closure>) -> Option<String> {
    handler_timing::lua_closure_source_label(state, func_ref)
}

fn handler_error_source_label(state: &LuaState, func_ref: GcRef<Closure>) -> Option<String> {
    let closure = state.gc.closures.get(func_ref)?;
    let lua_closure = closure.as_lua()?;
    let proto = lua_closure.proto.as_ref();
    if proto.short_source.is_empty() {
        return None;
    }

    Some(format!("{}:{}", proto.short_source, proto.line_defined))
}

fn record_frame_timing(state: &LuaState, owner_addon: Option<u16>, start: &Instant) {
    use crate::lua_api::env::WowLuaAppData;

    let Some(addon_idx) = owner_addon else {
        return;
    };
    let Some(app) = state.app_data::<WowLuaAppData>() else {
        return;
    };
    let Ok(mut sim) = app.sim_state.try_borrow_mut() else {
        return;
    };
    crate::lua_api::env_init::record_addon_span(&mut sim, addon_idx, *start);
}
