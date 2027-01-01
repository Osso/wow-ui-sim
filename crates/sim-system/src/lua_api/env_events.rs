use crate::lua_api::methods::val_to_string;
use rilua::Val;
use std::env;
use std::time::Instant;

pub type EventTraceLabel = (String, Instant);

pub fn event_dispatch_trace_enabled(event: &str) -> bool {
    let Some(filter) = env::var_os("WOW_SIM_TRACE_EVENT_DISPATCH") else {
        return false;
    };
    let filter = filter.to_string_lossy();
    filter == "*" || filter.split(',').any(|name| name.trim() == event)
}

pub fn trace_event_phase(event: &str, phase: &str, started: Instant) {
    if !event_dispatch_trace_enabled(event) {
        return;
    }
    eprintln!(
        "[event-dispatch] event={event} phase={phase} duration_ms={:.3}",
        started.elapsed().as_secs_f64() * 1000.0
    );
}

fn global_hash_entries(
    state: &rilua::vm::state::LuaState,
    globals: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> Vec<(Val, Val)> {
    state
        .gc
        .tables
        .get(globals)
        .map(|table| table.hash_entries())
        .unwrap_or_default()
}

fn slash_command_name(key: &str) -> Option<&str> {
    if !key.starts_with("SLASH_") {
        return None;
    }
    let suffix = &key[6..];
    let name = suffix.trim_end_matches(|c: char| c.is_ascii_digit());
    (!name.is_empty()).then_some(name)
}

pub fn matching_slash_handlers(
    state: &mut rilua::vm::state::LuaState,
    globals: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
    slash_table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
    command: &str,
) -> Vec<(String, Val)> {
    let entries = global_hash_entries(state, globals);
    let mut matches = Vec::new();

    for (key, value) in entries {
        let Some(key_string) = val_to_string(state, key) else {
            continue;
        };
        let Some(name) = slash_command_name(&key_string) else {
            continue;
        };
        let Some(slash_command) = val_to_string(state, value) else {
            continue;
        };
        if slash_command.to_lowercase() != command {
            continue;
        }

        let handler_key = state.gc.intern_string(name.as_bytes());
        let handler = state
            .gc
            .tables
            .get(slash_table_ref)
            .map(|table| table.get_str(handler_key, &state.gc.string_arena))
            .unwrap_or(Val::Nil);
        matches.push((name.to_string(), handler));
    }

    matches
}

/// The scripts that a key or a mouse button of the host starts. VERIFIED for
/// `OnMouseDown`, `OnMouseUp`, `OnKeyDown` and `OnEnterPressed` (clean room 633); the scripts of
/// a click share the scope of `fire_click_scripts`. UNKNOWN for the others: add-on code in them can reload the UI.
pub fn is_input_script(handler_name: &str) -> bool {
    matches!(
        handler_name,
        "OnDoubleClick"
            | "OnMouseDown"
            | "OnMouseUp"
            | "OnMouseWheel"
            | "OnHyperlinkClick"
            | "OnKeyDown"
            | "OnKeyUp"
            | "OnChar"
            | "OnEnterPressed"
            | "OnEscapePressed"
            | "OnSpacePressed"
            | "OnTabPressed"
    )
}
