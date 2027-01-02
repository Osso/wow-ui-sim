//! rilua RustFn equivalents: C_Timer API, layout bridge, and string.format patch.
//!
//! # Timer API (C_Timer)
//!
//! Mirrors `globals/timer_api.rs` but uses rilua's `RustFn` (stateless function
//! pointers) instead of mlua closures. Because `RustFn = fn(&mut LuaState) ->
//! LuaResult<u32>` cannot capture `Rc<RefCell<SimState>>`, state is accessed via
//! `state.app_data::<WowLuaAppData>()`.  Timer callbacks are stored in a rilua
//! registry table (`__rilua_timer_callbacks`, keyed by timer ID) so GC keeps them
//! alive without mlua RegistryKeys.
//!
//! # OnUpdate dispatch
//!
//! Already implemented in `script_helpers::dispatch_on_update`. No
//! additional RustFns are needed here; callers use that function directly.
//!
//! # Layout bridge
//!
//! `GetFrameRect` and the individual edge/size queries are provided as RustFns
//! that accept a frame-backed table as `self` (argument 1) and return WoW
//! UI-coordinate values.  They mirror `frame/methods/methods_rect.rs` but use
//! rilua state access via `methods::borrow_state`.
//!
//! # String format
//!
//! `register_string_format` patches `string.format` in the rilua VM with a
//! Lua-level shim (loaded via `rilua::Lua::exec`) that handles `%F` and
//! positional arguments (`%1$s`).  Since the format logic is pure string
//! manipulation it can live entirely in Lua; the Rust implementation in
//! `string_format.rs` stays on the mlua side only.

use crate::lua_api::env::WowLuaAppData;
use crate::lua_api::methods::create_table;
use crate::lua_api::methods::registry_get;
use crate::lua_api::methods::table_get;
use crate::lua_api::methods::table_set;
use crate::lua_api::next_timer_id;
use rilua::LuaResult;
use rilua::Val;
use rilua::runtime_error;
use rilua::vm::closure::{Closure, RustClosure, RustFn};
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use std::time::{Duration, Instant};

/// Registry key for the timer callback storage table.
pub const TIMER_CALLBACKS_KEY: &str = "__rilua_timer_callbacks";
pub const TIMER_CONTAINER_FUNCTION: &str = "__rilua_timer_function";
pub const TIMER_CONTAINER_OBJECT: &str = "__rilua_timer_container";

// ── Timer callback storage ───────────────────────────────────────────────────

/// Get or create the registry table that stores timer callbacks.
/// Returns a `GcRef<Table>` for the callback table.
pub fn timer_callback_table(state: &mut LuaState) -> rilua::vm::gc::arena::GcRef<Table> {
    let key_ref = state
        .gc
        .intern_string_static(TIMER_CALLBACKS_KEY.as_bytes());
    let registry = state.gc.tables.get(state.registry);
    if let Some(reg) = registry {
        if let Val::Table(t) = reg.get_str(key_ref, &state.gc.string_arena) {
            return t;
        }
    }
    let new_table = state.gc.alloc_table(Table::new());
    if let Some(reg) = state.gc.tables.get_mut(state.registry) {
        let _ = reg.raw_set(
            Val::Str(key_ref),
            Val::Table(new_table),
            &state.gc.string_arena,
        );
    }
    // Track the registry -> callback-table edge so the incremental collector
    // does not reclaim the freshly inserted table (the registry may already be
    // marked black). Without this, callbacks vanish under GC pressure.
    state.gc.barrier_back(state.registry);
    new_table
}

/// Store a callback `Val` for a timer ID in the registry table. The slot is tagged with the source
/// of the registering code, under which the callback runs (clean-room answer 593).
pub fn store_timer_callback(state: &mut LuaState, timer_id: u64, callback: Val) {
    let (stored_callback, source_callback) = timer_container_callback_record(state, callback);

    let source = super::taint::current_stack_taint(state);
    let table = timer_callback_table(state);
    if let Some(t) = state.gc.tables.get_mut(table) {
        let _ = t.raw_set(
            Val::Num(timer_id as f64),
            stored_callback,
            &state.gc.string_arena,
        );
        if let Some(source) = source {
            t.set_slot_taint_int(timer_id as i64, source);
        }
    }
    state.gc.barrier_back(table);
    if super::handler_timing::is_enabled() {
        let source = super::handler_timing::TimerCallbackSource::capture(state, source_callback);
        if let Some(app) = state.app_data::<WowLuaAppData>() {
            app.sim_state
                .borrow_mut()
                .timer_callback_sources
                .insert(timer_id, source);
        }
    }
}

fn timer_container_callback_record(state: &mut LuaState, container: Val) -> (Val, Val) {
    let Some((_, _, callback)) = function_container_data(state, container) else {
        return (container, container);
    };
    let record = create_table(state);
    table_set(state, record, TIMER_CONTAINER_FUNCTION, callback);
    table_set(state, record, TIMER_CONTAINER_OBJECT, container);
    (record, callback)
}

/// Read callback state from a modeled FunctionContainer's weak backing map.
pub fn function_container_data(state: &mut LuaState, object: Val) -> Option<(Val, Val, Val)> {
    if !matches!(object, Val::Userdata(_)) {
        return None;
    }
    let bridge = registry_get(state, "__wow_function_containers");
    let objects = table_get(state, bridge, "objects");
    let Val::Table(map) = objects else {
        return None;
    };
    let backing = state
        .gc
        .tables
        .get(map)?
        .get(object, &state.gc.string_arena);
    let Val::Table(_) = backing else { return None };
    let callback = table_get(state, backing, "_callback");
    matches!(callback, Val::Function(_)).then_some((objects, backing, callback))
}

/// Queue a Rust callback for the next timer-processing boundary.
pub fn defer_rust_event(
    state: &mut LuaState,
    dispatch: RustFn,
    label: &'static str,
) -> LuaResult<u64> {
    let callback = Val::Function(
        state
            .gc
            .alloc_closure(Closure::Rust(RustClosure::new(dispatch, label))),
    );
    defer_callback(state, callback)
}

/// Queue a function for the next timer-processing boundary.
pub fn defer_callback(state: &mut LuaState, callback: Val) -> LuaResult<u64> {
    let id = next_timer_id(state)?;
    store_timer_callback(state, id, callback);
    let app = state
        .app_data::<WowLuaAppData>()
        .ok_or_else(|| runtime_error("missing WowLuaAppData"))?;
    let (owner_addon, fire_at) = {
        let sim = app.sim_state.borrow();
        (
            sim.loading_addon_index.or(sim.executing_addon_index),
            sim.clock_now(),
        )
    };
    enqueue_rust_event_timer(&app, id, owner_addon, fire_at);
    Ok(id)
}

fn enqueue_rust_event_timer(
    app: &WowLuaAppData,
    id: u64,
    owner_addon: Option<u16>,
    fire_at: Instant,
) {
    let timer = RiluaPendingTimer {
        id,
        fire_at,
        interval: None,
        remaining: None,
        cancelled: false,
        owner_addon,
        callback_receives_timer: false,
        callback_arg: None,
    };
    app.sim_state.borrow_mut().rilua_timers.push_back(timer);
}

/// Retrieve a stored timer callback by ID.
pub fn get_timer_callback(state: &mut LuaState, timer_id: u64) -> Val {
    let key_ref = state
        .gc
        .intern_string_static(TIMER_CALLBACKS_KEY.as_bytes());
    // Resolve the callback table GcRef from the registry.
    let callback_table_ref = {
        let reg_key = state.registry;
        let Some(reg) = state.gc.tables.get(reg_key) else {
            return Val::Nil;
        };
        match reg.get_str(key_ref, &state.gc.string_arena) {
            Val::Table(t) => t,
            _ => return Val::Nil,
        }
    };
    // Look up the timer callback by ID.
    let Some(t) = state.gc.tables.get(callback_table_ref) else {
        return Val::Nil;
    };
    t.get(Val::Num(timer_id as f64), &state.gc.string_arena)
}

// ── RiluaPendingTimer ────────────────────────────────────────────────────────

/// A pending timer for the rilua VM. Unlike `PendingTimer` (which uses
/// `mlua::RegistryKey`), callbacks are stored in the rilua registry table
/// and referenced by ID. The `cancelled` flag is communicated by nilling
/// the callback entry in the registry table.
pub struct RiluaPendingTimer {
    /// Unique timer ID (shared key with `__rilua_timer_callbacks` table).
    pub id: u64,
    /// When this timer should fire.
    pub fire_at: Instant,
    /// Repeat interval (None = one-shot).
    pub interval: Option<Duration>,
    /// Remaining iterations for tickers with a limit.
    pub remaining: Option<i32>,
    /// Whether this timer has been cancelled.
    pub cancelled: bool,
    /// Addon that created this timer.
    pub owner_addon: Option<u16>,
    /// Whether the callback receives `callback_arg` as its first argument.
    pub callback_receives_timer: bool,
    /// NewTimer/NewTicker callback argument: a proxy of the container.
    pub callback_arg: Option<Val>,
}
