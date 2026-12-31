//! The lists of event callbacks, global and of frames (clean-room 411).
//!
//! One event has one global list and one list for each frame, both without a unit and for each
//! unit. While a list runs, its changes wait until the outermost pass of that list ends.

use crate::loader::stack_taint::with_source;
use crate::lua_api::methods::{
    create_table, registry_get, registry_table_or_create, table_get, table_set, val_to_string,
};
use crate::lua_api::script_helpers::{call_function_reporting, root_dispatch_values};
use crate::lua_api::taint::current_stack_taint;
use rilua::Val;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;

/// Event name -> array of lists, in the order of their first registration. A list is a table with
/// `frame` (nil for the global list), `unit`, `callbacks`, `running` and `pending`.
const REGISTRY_KEY: &str = "__event_callback_lists";

/// The list of one registration. `frame` is `Val::Nil` for the global functions.
pub(crate) struct CallbackList<'a> {
    pub(crate) event: &'a str,
    pub(crate) frame: Val,
    pub(crate) unit: Option<&'a str>,
}

#[derive(Clone, Copy)]
enum Change {
    Add(Val),
    Remove(Val),
    Clear,
}

impl Change {
    /// The client compares holders: a container is its own holder, and each call with a plain
    /// function makes a new one. So a function is added each time and never found again.
    fn apply(self, callbacks: &mut Vec<Val>) {
        let position = |callback: Val| {
            matches!(callback, Val::Userdata(_))
                .then(|| callbacks.iter().position(|entry| *entry == callback))
                .flatten()
        };
        match self {
            Self::Add(callback) => {
                if position(callback).is_none() {
                    callbacks.push(callback);
                }
            }
            Self::Remove(callback) => {
                if let Some(index) = position(callback) {
                    callbacks.swap_remove(index);
                }
            }
            Self::Clear => callbacks.clear(),
        }
    }

    fn to_pair(self) -> [Val; 2] {
        match self {
            Self::Add(callback) => [Val::Bool(true), callback],
            Self::Remove(callback) => [Val::Bool(false), callback],
            Self::Clear => [Val::Bool(false), Val::Bool(false)],
        }
    }

    fn from_pair(pair: &[Val]) -> Self {
        match (pair[0], pair[1]) {
            (Val::Bool(true), callback) => Self::Add(callback),
            (_, Val::Bool(false)) => Self::Clear,
            (_, callback) => Self::Remove(callback),
        }
    }
}

/// The `Invoke` function of a function container; `None` for every other value.
pub(crate) fn container_invoker(state: &mut LuaState, callback: Val) -> Option<Val> {
    if !matches!(callback, Val::Userdata(_)) {
        return None;
    }
    let bridge = registry_get(state, "__wow_function_containers");
    let Val::Table(objects) = table_get(state, bridge, "objects") else {
        return None;
    };
    let backing = state
        .gc
        .tables
        .get(objects)?
        .get(callback, &state.gc.string_arena);
    if !matches!(backing, Val::Table(_)) {
        return None;
    }
    let invoke = table_get(state, bridge, "invoke");
    matches!(invoke, Val::Function(_)).then_some(invoke)
}

pub(crate) fn is_event_callback(state: &mut LuaState, value: Val) -> bool {
    matches!(value, Val::Function(_)) || container_invoker(state, value).is_some()
}

pub(crate) fn register(state: &mut LuaState, target: &CallbackList<'_>, callback: Val) {
    let list = find_list(state, target).unwrap_or_else(|| create_list(state, target));
    let holder = hold_with_source(state, callback);
    change_list(state, list, Change::Add(holder));
}

#[cfg(not(feature = "client-wrath"))]
pub(crate) fn unregister(state: &mut LuaState, target: &CallbackList<'_>, callback: Val) {
    if let Some(list) = find_list(state, target) {
        change_list(state, list, Change::Remove(callback));
    }
}

/// Remove the callbacks of the frame for the event, unit callbacks included. True if one existed.
pub(crate) fn remove_frame_callbacks(state: &mut LuaState, frame: Val, event: &str) -> bool {
    let lists = lists_of_event(state, event);
    clear_lists_of_frame(state, &lists, frame)
}

pub(crate) fn remove_all_frame_callbacks(state: &mut LuaState, frame: Val) {
    let Val::Table(events) = registry_get(state, REGISTRY_KEY) else {
        return;
    };
    let events = state.gc.tables.get(events).map(Table::hash_entries);
    for (_, lists) in events.unwrap_or_default() {
        let lists = read_array(state, lists);
        clear_lists_of_frame(state, &lists, frame);
    }
}

fn clear_lists_of_frame(state: &mut LuaState, lists: &[Val], frame: Val) -> bool {
    let mut existed = false;
    for &list in lists {
        if table_get(state, list, "frame") == frame && !callbacks_of(state, list).is_empty() {
            change_list(state, list, Change::Clear);
            existed = true;
        }
    }
    existed
}

/// Run the callbacks of one event: those without a unit, then those of the unit in the payload;
/// in both groups the global list, then the lists of frames.
///
/// The client order between frames is that of a hash table; the simulator uses the order of the
/// first registration.
pub(crate) fn dispatch(state: &mut LuaState, event: &str, payload: &[Val]) {
    if lists_of_event(state, event).is_empty() {
        return;
    }
    let saved_top = root_dispatch_values(state, &[], payload);
    let unit = payload.first().and_then(|unit| val_to_string(state, *unit));
    for unit in std::iter::once(None).chain(unit.as_deref().map(Some)) {
        for global in [true, false] {
            // Read here: an earlier callback can make the first list of a frame.
            for list in lists_of_event(state, event) {
                let is_global = table_get(state, list, "frame") == Val::Nil;
                if is_global == global && unit_of(state, list).as_deref() == unit {
                    run_list(state, list, payload);
                }
            }
        }
    }
    state.top = saved_top;
}

/// A plain function runs under the source of the code that registered it. INFERRED for Retail and
/// Forever, UNKNOWN on PTR and Mists (clean-room answer 593). Secure code needs no holder.
fn hold_with_source(state: &mut LuaState, callback: Val) -> Val {
    let source = matches!(callback, Val::Function(_))
        .then(|| current_stack_taint(state))
        .flatten();
    let Some(source) = source else {
        return callback;
    };
    let holder = create_table(state);
    table_set(state, holder, "callback", callback);
    let source = Val::Str(state.gc.intern_string(source.as_bytes()));
    table_set(state, holder, "source", source);
    holder
}

/// The registry keeps the list, and the list keeps its callbacks: they do not change in a pass.
fn run_list(state: &mut LuaState, list: Val, payload: &[Val]) {
    let callbacks = callbacks_of(state, list);
    if callbacks.is_empty() {
        return;
    }
    let mut args = Vec::with_capacity(payload.len() + 1);
    args.push(table_get(state, list, "frame"));
    args.extend_from_slice(payload);

    let nested = is_running(state, list);
    table_set(state, list, "running", Val::Bool(true));
    for callback in callbacks {
        run_callback(state, callback, &args);
    }
    if !nested {
        table_set(state, list, "running", Val::Nil);
        apply_pending_changes(state, list);
    }
}

/// The error handler gets the error, and the callback stays registered. This call counts the
/// depth: a callback that sends its own event again must end.
fn run_callback(state: &mut LuaState, callback: Val, args: &[Val]) {
    if matches!(callback, Val::Table(_)) {
        let function = table_get(state, callback, "callback");
        let source = table_get(state, callback, "source");
        let source = val_to_string(state, source);
        let _ = with_source(state, source.as_deref(), |state| {
            call_function_reporting(state, function, args)
        });
        return;
    }
    let _ = match container_invoker(state, callback) {
        Some(invoke) => {
            let mut container_args = Vec::with_capacity(args.len() + 1);
            container_args.push(callback);
            container_args.extend_from_slice(args);
            call_function_reporting(state, invoke, &container_args)
        }
        None => call_function_reporting(state, callback, args),
    };
}

fn change_list(state: &mut LuaState, list: Val, change: Change) {
    if is_running(state, list) {
        let pending = table_get(state, list, "pending");
        let mut pending = read_array(state, pending);
        pending.extend(change.to_pair());
        set_array(state, list, "pending", &pending);
        return;
    }
    let mut callbacks = callbacks_of(state, list);
    change.apply(&mut callbacks);
    set_array(state, list, "callbacks", &callbacks);
}

fn apply_pending_changes(state: &mut LuaState, list: Val) {
    let pending = table_get(state, list, "pending");
    let pending = read_array(state, pending);
    if pending.is_empty() {
        return;
    }
    let mut callbacks = callbacks_of(state, list);
    for pair in pending.chunks_exact(2) {
        Change::from_pair(pair).apply(&mut callbacks);
    }
    set_array(state, list, "callbacks", &callbacks);
    table_set(state, list, "pending", Val::Nil);
}

fn find_list(state: &mut LuaState, target: &CallbackList<'_>) -> Option<Val> {
    lists_of_event(state, target.event)
        .into_iter()
        .find(|list| {
            table_get(state, *list, "frame") == target.frame
                && unit_of(state, *list).as_deref() == target.unit
        })
}

fn create_list(state: &mut LuaState, target: &CallbackList<'_>) -> Val {
    let list = create_table(state);
    table_set(state, list, "frame", target.frame);
    if let Some(unit) = target.unit {
        let unit = Val::Str(state.gc.intern_string(unit.as_bytes()));
        table_set(state, list, "unit", unit);
    }
    let mut lists = lists_of_event(state, target.event);
    lists.push(list);
    let events = registry_table_or_create(state, REGISTRY_KEY);
    set_array(state, events, target.event, &lists);
    list
}

fn lists_of_event(state: &mut LuaState, event: &str) -> Vec<Val> {
    let events = registry_get(state, REGISTRY_KEY);
    let lists = table_get(state, events, event);
    read_array(state, lists)
}

fn callbacks_of(state: &mut LuaState, list: Val) -> Vec<Val> {
    let callbacks = table_get(state, list, "callbacks");
    read_array(state, callbacks)
}

fn unit_of(state: &mut LuaState, list: Val) -> Option<String> {
    let unit = table_get(state, list, "unit");
    val_to_string(state, unit)
}

fn is_running(state: &mut LuaState, list: Val) -> bool {
    table_get(state, list, "running") == Val::Bool(true)
}

fn read_array(state: &LuaState, array: Val) -> Vec<Val> {
    let Val::Table(array) = array else {
        return Vec::new();
    };
    let Some(array) = state.gc.tables.get(array) else {
        return Vec::new();
    };
    (1..)
        .map(|index| array.get_int(index))
        .take_while(|value| !matches!(value, Val::Nil))
        .collect()
}

fn set_array(state: &mut LuaState, table: Val, key: &str, values: &[Val]) {
    let array = state.gc.alloc_table(Table::new());
    if let Some(new) = state.gc.tables.get_mut(array) {
        for (index, value) in values.iter().enumerate() {
            let _ = new.raw_set(Val::Num((index + 1) as f64), *value, &state.gc.string_arena);
        }
    }
    state.gc.barrier_back(array);
    table_set(state, table, key, Val::Table(array));
}
